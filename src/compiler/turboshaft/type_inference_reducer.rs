// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-reducer.h

use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::fast::scope;
use crate::include::v8_internal::TagRange;
use crate::lib::algorithm::reverse;
use crate::lib::array::array;
use crate::lib::functional::{
    Construct_3, Construct_4, Construct_8, __policy_func_117, __policy_func_15, __policy_func_169, function_114,
    function_13, function_3,
};
use crate::lib::optional::{NULLOPT, OptionalTypeSnapshotTableKey, optional};
use crate::lib::ostream::basic_ostream;
use crate::lib::string::basic_string;
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::Flags;
use crate::src::base::logging::v8_fatal;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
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
    CheckMapsFlag, ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::explicit_truncation_reducer;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerAssertTypesReducer, AssemblerData, AssemblerOpInterface, AssemblerTypedOptimizationsReducer, Construct,
    CurrentBlock, Destroy, EmitProjectionReducerTypedOptimizationsReducer, GraphEmitterAssertTypesReducer,
    GraphEmitterTypedOptimizationsReducer, GraphZone, InputGraph, ModifiableInputGraph, OutputGraph, PhaseZone,
    ReduceAbortCsaDcheck, ReduceAllocate, ReduceAnyConvertExtern, ReduceArgumentsLength, ReduceArrayAtomicRmw,
    ReduceArrayGet, ReduceArrayLength, ReduceArraySet, ReduceAssertNotNull, ReduceAssumeMap, ReduceAtomicRmw,
    ReduceAtomicWord32Pair, ReduceBigintBinop, ReduceBigintComparison, ReduceBigintUnary,
    ReduceBitcastWord32PairToFloat64, ReduceChange, ReduceChangeOrDeopt, ReduceCheckEqualsInternalizedString,
    ReduceCheckHomomorphic, ReduceCheckMaglevType, ReduceCheckMaps, ReduceCheckedClosure, ReduceComment,
    ReduceCompareMaps, ReduceConvert, ReduceConvertJsPrimitiveToObject, ReduceConvertJsPrimitiveToUntagged,
    ReduceConvertJsPrimitiveToUntaggedOrDeopt, ReduceConvertUntaggedToJsPrimitive, ReduceConvertWordToSmiOrDeopt,
    ReduceDead, ReduceDebugBreak, ReduceDebugPrint, ReduceDeoptimize, ReduceDeoptimizeIf, ReduceDoubleArrayMinMax,
    ReduceEnsureWritableFastElements, ReduceExternConvertAny, ReduceFindOrderedHashEntry, ReduceFloat64SameValue,
    ReduceFloatIs, ReduceFloatUnary, ReduceFrameConstant, ReduceFrameState, ReduceGetContinuationPreservedEmbedderData,
    ReduceGlobalGet, ReduceGlobalSet, ReduceIsNull, ReduceIsRootConstant, ReduceJsStackCheck, ReduceLoad,
    ReduceLoadDataViewElement, ReduceLoadExternalPointer, ReduceLoadFieldByIndex, ReduceLoadMessage,
    ReduceLoadRootRegister, ReduceLoadStackArgument, ReduceLoadStackPointer, ReduceLoadTrustedPointer,
    ReduceLoadTypedElement, ReduceMajorGcForCompilerTesting, ReduceMakeTuple, ReduceMaybeGrowFastElements,
    ReduceMemoryBarrier, ReduceMemoryCopy, ReduceMemoryFill, ReduceNewArgumentsElements, ReduceNewArray,
    ReduceNewConsString, ReduceNull, ReduceObjectIs, ReduceObjectIsNumericValue, ReduceOperation, ReduceOperation_10,
    ReduceOperation_100, ReduceOperation_101, ReduceOperation_102, ReduceOperation_103, ReduceOperation_104,
    ReduceOperation_105, ReduceOperation_106, ReduceOperation_107, ReduceOperation_108, ReduceOperation_109,
    ReduceOperation_11, ReduceOperation_110, ReduceOperation_111, ReduceOperation_112, ReduceOperation_113,
    ReduceOperation_114, ReduceOperation_115, ReduceOperation_116, ReduceOperation_117, ReduceOperation_118,
    ReduceOperation_12, ReduceOperation_122, ReduceOperation_124, ReduceOperation_126, ReduceOperation_129,
    ReduceOperation_13, ReduceOperation_130, ReduceOperation_131, ReduceOperation_132, ReduceOperation_133,
    ReduceOperation_134, ReduceOperation_135, ReduceOperation_136, ReduceOperation_137, ReduceOperation_138,
    ReduceOperation_139, ReduceOperation_14, ReduceOperation_140, ReduceOperation_141, ReduceOperation_142,
    ReduceOperation_143, ReduceOperation_144, ReduceOperation_145, ReduceOperation_146, ReduceOperation_147,
    ReduceOperation_148, ReduceOperation_149, ReduceOperation_15, ReduceOperation_150, ReduceOperation_151,
    ReduceOperation_152, ReduceOperation_153, ReduceOperation_154, ReduceOperation_155, ReduceOperation_156,
    ReduceOperation_157, ReduceOperation_158, ReduceOperation_159, ReduceOperation_16, ReduceOperation_160,
    ReduceOperation_161, ReduceOperation_162, ReduceOperation_163, ReduceOperation_164, ReduceOperation_165,
    ReduceOperation_166, ReduceOperation_167, ReduceOperation_168, ReduceOperation_169, ReduceOperation_17,
    ReduceOperation_170, ReduceOperation_171, ReduceOperation_172, ReduceOperation_173, ReduceOperation_174,
    ReduceOperation_175, ReduceOperation_176, ReduceOperation_177, ReduceOperation_178, ReduceOperation_179,
    ReduceOperation_18, ReduceOperation_180, ReduceOperation_181, ReduceOperation_182, ReduceOperation_183,
    ReduceOperation_187, ReduceOperation_19, ReduceOperation_2, ReduceOperation_20, ReduceOperation_21,
    ReduceOperation_22, ReduceOperation_23, ReduceOperation_24, ReduceOperation_25, ReduceOperation_26,
    ReduceOperation_27, ReduceOperation_28, ReduceOperation_29, ReduceOperation_3, ReduceOperation_30,
    ReduceOperation_31, ReduceOperation_32, ReduceOperation_33, ReduceOperation_34, ReduceOperation_35,
    ReduceOperation_36, ReduceOperation_37, ReduceOperation_38, ReduceOperation_39, ReduceOperation_4,
    ReduceOperation_40, ReduceOperation_41, ReduceOperation_42, ReduceOperation_43, ReduceOperation_44,
    ReduceOperation_45, ReduceOperation_46, ReduceOperation_47, ReduceOperation_48, ReduceOperation_49,
    ReduceOperation_5, ReduceOperation_50, ReduceOperation_51, ReduceOperation_53, ReduceOperation_54,
    ReduceOperation_55, ReduceOperation_56, ReduceOperation_57, ReduceOperation_58, ReduceOperation_59,
    ReduceOperation_6, ReduceOperation_60, ReduceOperation_61, ReduceOperation_62, ReduceOperation_63,
    ReduceOperation_64, ReduceOperation_65, ReduceOperation_66, ReduceOperation_67, ReduceOperation_68,
    ReduceOperation_69, ReduceOperation_7, ReduceOperation_70, ReduceOperation_71, ReduceOperation_72,
    ReduceOperation_73, ReduceOperation_74, ReduceOperation_75, ReduceOperation_76, ReduceOperation_77,
    ReduceOperation_78, ReduceOperation_79, ReduceOperation_8, ReduceOperation_80, ReduceOperation_81,
    ReduceOperation_82, ReduceOperation_83, ReduceOperation_84, ReduceOperation_85, ReduceOperation_86,
    ReduceOperation_87, ReduceOperation_88, ReduceOperation_89, ReduceOperation_9, ReduceOperation_90,
    ReduceOperation_91, ReduceOperation_92, ReduceOperation_93, ReduceOperation_94, ReduceOperation_95,
    ReduceOperation_96, ReduceOperation_97, ReduceOperation_98, ReduceOperation_99, ReduceOsrValue,
    ReduceOverflowCheckedUnary, ReduceParameter, ReducePause, ReducePendingLoopPhi, ReducePhi, ReducePrepareForLoop,
    ReduceProcessWasmArgument, ReduceRetain, ReduceReturn, ReduceRootConstant, ReduceRttCanon, ReduceRuntimeAbort,
    ReduceSameValue, ReduceSelect, ReduceSetContinuationPreservedEmbedderData, ReduceSetStackPointer, ReduceShift,
    ReduceSimd128Binop, ReduceSimd128Constant, ReduceSimd128ExtractLane, ReduceSimd128LaneMemory,
    ReduceSimd128LoadPairDeinterleave, ReduceSimd128LoadTransform, ReduceSimd128MoveLane, ReduceSimd128Reduce,
    ReduceSimd128ReplaceLane, ReduceSimd128Shift, ReduceSimd128Shuffle, ReduceSimd128Splat, ReduceSimd128Ternary,
    ReduceSimd128Test, ReduceSimd128Unary, ReduceSimd256Binop, ReduceSimd256Constant, ReduceSimd256Extract128Lane,
    ReduceSimd256LoadTransform, ReduceSimd256Shift, ReduceSimd256Shufd, ReduceSimd256Shufps, ReduceSimd256Splat,
    ReduceSimd256Ternary, ReduceSimd256Unary, ReduceSimd256Unpack, ReduceSimdPack128To256,
    ReduceStackPointerGreaterThan, ReduceStackSlot, ReduceStaticAssert, ReduceStore, ReduceStoreDataViewElement,
    ReduceStoreMessage, ReduceStoreTypedElement, ReduceStringAsWtf16, ReduceStringAt, ReduceStringComparison,
    ReduceStringConcat, ReduceStringFromCodePointAt, ReduceStringIndexOf, ReduceStringLength,
    ReduceStringOrOddballStrictEqual, ReduceStringPrepareForGetCodeUnit, ReduceStringSlice, ReduceStringSubstring,
    ReduceStructAtomicRmw, ReduceStructGet, ReduceStructSet, ReduceTaggedBitcast, ReduceTailCall,
    ReduceTransitionAndStoreArrayElement, ReduceTransitionElementsKind, ReduceTransitionElementsKindOrCheckMap,
    ReduceTrapIf, ReduceTruncateJsPrimitiveToUntagged, ReduceTruncateJsPrimitiveToWord32OrDeopt, ReduceTryChange,
    ReduceTypedArrayLength, ReduceUnreachable, ReduceWasmAllocateArray, ReduceWasmAllocateStruct,
    ReduceWasmFxArgBuffer, ReduceWasmIncCoverageCounter, ReduceWasmRefFunc, ReduceWasmStackCheck, ReduceWasmTrap,
    ReduceWasmTypeAnnotation, ReduceWasmTypeCast, ReduceWasmTypeCheck, ReduceWeakCollectionGet, ReduceWord32PairBinop,
    ReduceWord64Add3, ReduceWord64AddSub128Binop, ReduceWord64MulWide, ReduceWordBinopDeoptOnOverflow, ReduceWordUnary,
    ReducerBase, RemoveLast,
};
use crate::src::compiler::turboshaft::assert_types_reducer::ReduceInputGraphOperation;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{
    Any, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnionFloat32, UntaggedUnionWord32,
    UntaggedUnionWord64, V, WordWithBits,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::Call_2;
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOpKind, ArraySetOpKind, AtomicRMWOp, AtomicRMWOpBinOp, AtomicWord32PairOpKind, BigIntBinopOpKind,
    BigIntComparisonOpKind, BigIntUnaryOpKind, BranchOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOpKind,
    ComparisonOpKind, ConstantOpKind, ConstantOpStorage, ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ConvertJSPrimitiveToUntaggedOpUntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOpKind,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOpInputInterpretation, DoubleArrayMinMaxOpKind, FastApiCallParameters,
    FindOrderedHashEntryOpKind, FloatBinopOpKind, FloatUnaryOpKind, FrameConstantOpKind, GenericBinopOpKind,
    GenericUnopOpKind, JSStackCheckOpKind, LaneKind, LoadOp, LoadOpKind, MakeTupleOp, NewArrayOpKind, NumericKind,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Operation, OperationT, OutputsRep,
    OverflowCheckedBinopOpKind, OverflowCheckedUnaryOpKind, SameValueOpMode, SelectOpImplementation, ShiftOpKind,
    Simd128BinopOpKind, Simd128ExtractLaneOpKind, Simd128LaneMemoryOpMode, Simd128LoadPairDeinterleaveOpKind,
    Simd128LoadTransformOpTransformKind, Simd128ReduceOpKind, Simd128ReplaceLaneOpKind, Simd128ShiftOpKind,
    Simd128ShuffleOpKind, Simd128SplatOpKind, Simd128TernaryOpKind, Simd128TestOpKind, Simd128UnaryOpKind,
    Simd256BinopOpKind, Simd256LoadTransformOpTransformKind, Simd256ShiftOpKind, Simd256SplatOpKind,
    Simd256TernaryOpKind, Simd256UnaryOpKind, Simd256UnpackOpKind, StringAtOpKind, StringComparisonOpKind,
    StringToCaseIntlOpKind, StructSetOpKind, SwitchOpCase, TSCallDescriptor, TaggedBitcastOpKind,
    TransitionAndStoreArrayElementOpKind, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TryChangeOpKind, Word32PairBinopOpKind, Word64AddSub128BinopOpKind,
    Word64MulWideOpKind, WordBinopDeoptOnOverflowOpKind, WordBinopOpKind, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::phase::Call;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    GrowingBlockSidetableSnapshotTableSnapshot, GrowingOpIndexSidetable, GrowingSidetableSnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::type_inference_analysis::TypeInferenceAnalysis;
use crate::src::compiler::turboshaft::typer::{BranchRefinements, Typer};
use crate::src::compiler::turboshaft::types::{TupleType, Type};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    New, ReduceInputGraph, UniformReducerAdapter, UniformReducerAdapterReduceAbortCSADcheckContinuation,
    UniformReducerAdapterReduceAllocateContinuation, UniformReducerAdapterReduceAnyConvertExternContinuation,
    UniformReducerAdapterReduceArgumentsLengthContinuation, UniformReducerAdapterReduceArrayAtomicRMWContinuation,
    UniformReducerAdapterReduceArrayGetContinuation, UniformReducerAdapterReduceArrayLengthContinuation,
    UniformReducerAdapterReduceArraySetContinuation, UniformReducerAdapterReduceAssertNotNullContinuation,
    UniformReducerAdapterReduceAssumeMapContinuation, UniformReducerAdapterReduceAtomicRMWContinuation,
    UniformReducerAdapterReduceAtomicWord32PairContinuation, UniformReducerAdapterReduceBigIntBinopContinuation,
    UniformReducerAdapterReduceBigIntComparisonContinuation, UniformReducerAdapterReduceBigIntUnaryContinuation,
    UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation, UniformReducerAdapterReduceBranchContinuation,
    UniformReducerAdapterReduceBranchContinuationAssertTypesReducer, UniformReducerAdapterReduceCallContinuation,
    UniformReducerAdapterReduceCallContinuationAssertTypesReducer,
    UniformReducerAdapterReduceCatchBlockBeginContinuation,
    UniformReducerAdapterReduceCatchBlockBeginContinuationAssertTypesReducer,
    UniformReducerAdapterReduceChangeContinuation, UniformReducerAdapterReduceChangeOrDeoptContinuation,
    UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapterReduceCheckHomomorphicContinuation, UniformReducerAdapterReduceCheckMaglevTypeContinuation,
    UniformReducerAdapterReduceCheckMapsContinuation, UniformReducerAdapterReduceCheckedClosureContinuation,
    UniformReducerAdapterReduceCommentContinuation, UniformReducerAdapterReduceCompareMapsContinuation,
    UniformReducerAdapterReduceConvertContinuation, UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation, UniformReducerAdapterReduceDeadContinuation,
    UniformReducerAdapterReduceDebugBreakContinuation, UniformReducerAdapterReduceDebugPrintContinuation,
    UniformReducerAdapterReduceDeoptimizeContinuation, UniformReducerAdapterReduceDeoptimizeIfContinuation,
    UniformReducerAdapterReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapterReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapterReduceExternConvertAnyContinuation, UniformReducerAdapterReduceFastApiCallContinuation,
    UniformReducerAdapterReduceFastApiCallContinuationAssertTypesReducer,
    UniformReducerAdapterReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapterReduceFloat64SameValueContinuation, UniformReducerAdapterReduceFloatIsContinuation,
    UniformReducerAdapterReduceFloatUnaryContinuation, UniformReducerAdapterReduceFrameConstantContinuation,
    UniformReducerAdapterReduceFrameStateContinuation, UniformReducerAdapterReduceGenericBinopContinuation,
    UniformReducerAdapterReduceGenericBinopContinuationAssertTypesReducer,
    UniformReducerAdapterReduceGenericUnopContinuation,
    UniformReducerAdapterReduceGenericUnopContinuationAssertTypesReducer,
    UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapterReduceGlobalGetContinuation, UniformReducerAdapterReduceGlobalSetContinuation,
    UniformReducerAdapterReduceGotoContinuation, UniformReducerAdapterReduceGotoContinuationAssertTypesReducer,
    UniformReducerAdapterReduceIsNullContinuation, UniformReducerAdapterReduceIsRootConstantContinuation,
    UniformReducerAdapterReduceJSStackCheckContinuation, UniformReducerAdapterReduceLoadContinuation,
    UniformReducerAdapterReduceLoadDataViewElementContinuation,
    UniformReducerAdapterReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapterReduceLoadDictionaryFieldContinuationAssertTypesReducer,
    UniformReducerAdapterReduceLoadExternalPointerContinuation,
    UniformReducerAdapterReduceLoadFieldByIndexContinuation, UniformReducerAdapterReduceLoadMessageContinuation,
    UniformReducerAdapterReduceLoadRootRegisterContinuation, UniformReducerAdapterReduceLoadStackArgumentContinuation,
    UniformReducerAdapterReduceLoadStackPointerContinuation, UniformReducerAdapterReduceLoadTrustedPointerContinuation,
    UniformReducerAdapterReduceLoadTypedElementContinuation,
    UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation, UniformReducerAdapterReduceMakeTupleContinuation,
    UniformReducerAdapterReduceMaybeGrowFastElementsContinuation, UniformReducerAdapterReduceMemoryBarrierContinuation,
    UniformReducerAdapterReduceMemoryCopyContinuation, UniformReducerAdapterReduceMemoryFillContinuation,
    UniformReducerAdapterReduceNewArgumentsElementsContinuation, UniformReducerAdapterReduceNewArrayContinuation,
    UniformReducerAdapterReduceNewConsStringContinuation, UniformReducerAdapterReduceNullContinuation,
    UniformReducerAdapterReduceObjectIsContinuation, UniformReducerAdapterReduceObjectIsNumericValueContinuation,
    UniformReducerAdapterReduceOsrValueContinuation, UniformReducerAdapterReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapterReduceParameterContinuation, UniformReducerAdapterReducePauseContinuation,
    UniformReducerAdapterReducePrepareForLoopContinuation, UniformReducerAdapterReduceProcessWasmArgumentContinuation,
    UniformReducerAdapterReduceRetainContinuation, UniformReducerAdapterReduceReturnContinuation,
    UniformReducerAdapterReduceRootConstantContinuation, UniformReducerAdapterReduceRttCanonContinuation,
    UniformReducerAdapterReduceRuntimeAbortContinuation, UniformReducerAdapterReduceSameValueContinuation,
    UniformReducerAdapterReduceSelectContinuation,
    UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapterReduceSetStackPointerContinuation, UniformReducerAdapterReduceShiftContinuation,
    UniformReducerAdapterReduceSimd128BinopContinuation, UniformReducerAdapterReduceSimd128ConstantContinuation,
    UniformReducerAdapterReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapterReduceSimd128LaneMemoryContinuation,
    UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuation,
    UniformReducerAdapterReduceSimd128LoadTransformContinuation,
    UniformReducerAdapterReduceSimd128MoveLaneContinuation, UniformReducerAdapterReduceSimd128ReduceContinuation,
    UniformReducerAdapterReduceSimd128ReplaceLaneContinuation, UniformReducerAdapterReduceSimd128ShiftContinuation,
    UniformReducerAdapterReduceSimd128ShuffleContinuation, UniformReducerAdapterReduceSimd128SplatContinuation,
    UniformReducerAdapterReduceSimd128TernaryContinuation, UniformReducerAdapterReduceSimd128TestContinuation,
    UniformReducerAdapterReduceSimd128UnaryContinuation, UniformReducerAdapterReduceSimd256BinopContinuation,
    UniformReducerAdapterReduceSimd256ConstantContinuation,
    UniformReducerAdapterReduceSimd256Extract128LaneContinuation,
    UniformReducerAdapterReduceSimd256LoadTransformContinuation, UniformReducerAdapterReduceSimd256ShiftContinuation,
    UniformReducerAdapterReduceSimd256ShufdContinuation, UniformReducerAdapterReduceSimd256ShufpsContinuation,
    UniformReducerAdapterReduceSimd256SplatContinuation, UniformReducerAdapterReduceSimd256TernaryContinuation,
    UniformReducerAdapterReduceSimd256UnaryContinuation, UniformReducerAdapterReduceSimd256UnpackContinuation,
    UniformReducerAdapterReduceSimdPack128To256Continuation,
    UniformReducerAdapterReduceStackPointerGreaterThanContinuation, UniformReducerAdapterReduceStackSlotContinuation,
    UniformReducerAdapterReduceStaticAssertContinuation, UniformReducerAdapterReduceStoreContinuation,
    UniformReducerAdapterReduceStoreDataViewElementContinuation, UniformReducerAdapterReduceStoreMessageContinuation,
    UniformReducerAdapterReduceStoreTypedElementContinuation, UniformReducerAdapterReduceStringAsWtf16Continuation,
    UniformReducerAdapterReduceStringAtContinuation, UniformReducerAdapterReduceStringComparisonContinuation,
    UniformReducerAdapterReduceStringConcatContinuation, UniformReducerAdapterReduceStringFromCodePointAtContinuation,
    UniformReducerAdapterReduceStringIndexOfContinuation, UniformReducerAdapterReduceStringLengthContinuation,
    UniformReducerAdapterReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapterReduceStringLocaleCompareIntlContinuationAssertTypesReducer,
    UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuation,
    UniformReducerAdapterReduceStringSliceContinuation, UniformReducerAdapterReduceStringSubstringContinuation,
    UniformReducerAdapterReduceStringToCaseIntlContinuation,
    UniformReducerAdapterReduceStringToCaseIntlContinuationAssertTypesReducer,
    UniformReducerAdapterReduceStructAtomicRMWContinuation, UniformReducerAdapterReduceStructGetContinuation,
    UniformReducerAdapterReduceStructSetContinuation, UniformReducerAdapterReduceSwitchContinuation,
    UniformReducerAdapterReduceSwitchContinuationAssertTypesReducer,
    UniformReducerAdapterReduceTaggedBitcastContinuation, UniformReducerAdapterReduceTailCallContinuation,
    UniformReducerAdapterReduceToNumberOrNumericContinuation,
    UniformReducerAdapterReduceToNumberOrNumericContinuationAssertTypesReducer,
    UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapterReduceTransitionElementsKindContinuation,
    UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapterReduceTrapIfContinuation,
    UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapterReduceTryChangeContinuation, UniformReducerAdapterReduceTypedArrayLengthContinuation,
    UniformReducerAdapterReduceUnreachableContinuation, UniformReducerAdapterReduceWasmAllocateArrayContinuation,
    UniformReducerAdapterReduceWasmAllocateStructContinuation, UniformReducerAdapterReduceWasmFXArgBufferContinuation,
    UniformReducerAdapterReduceWasmIncCoverageCounterContinuation, UniformReducerAdapterReduceWasmRefFuncContinuation,
    UniformReducerAdapterReduceWasmStackCheckContinuation, UniformReducerAdapterReduceWasmTrapContinuation,
    UniformReducerAdapterReduceWasmTypeAnnotationContinuation, UniformReducerAdapterReduceWasmTypeCastContinuation,
    UniformReducerAdapterReduceWasmTypeCheckContinuation, UniformReducerAdapterReduceWeakCollectionGetContinuation,
    UniformReducerAdapterReduceWord32PairBinopContinuation, UniformReducerAdapterReduceWord64Add3Continuation,
    UniformReducerAdapterReduceWord64AddSub128BinopContinuation, UniformReducerAdapterReduceWord64MulWideContinuation,
    UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation, UniformReducerAdapterReduceWordUnaryContinuation,
    UniformReducerAdapterTypedOptimizationsReducer,
};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::contexts::Context;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::map::Map;
use crate::src::objects::objects::ObjectConversion;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

#[inline(always)]
pub unsafe fn can_be_typed<Op: Copy>(operation: *const Op) -> bool
where
    Op: OutputsRep,
{
    <Op as OutputsRep>::outputs_rep(operation).size() > 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerArgs {
    pub input_graph_typing: InputGraphTyping,
    pub output_graph_typing: OutputGraphTyping,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InputGraphTyping {
    /// Do not compute types for the input graph.
    None,
    /// Run a complete fixpoint analysis on the input graph.
    Precise,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OutputGraphTyping {
    /// Do not compute types for the output graph.
    None,
    /// Reuse types of the input graph where
    /// possible.
    PreserveFromInputGraph,
    /// Reuse types of the input graph and compute types
    /// for new nodes and more precise types where
    /// possible.
    RefineFromInputGraph,
}

impl TypeInferenceReducerArgs {
    #[inline]
    pub unsafe fn new(input_graph_typing: InputGraphTyping, output_graph_typing: OutputGraphTyping) -> Self {
        Self { input_graph_typing, output_graph_typing }
    }
}

/// TypeInferenceReducer is the central component to infer types for Turboshaft
/// graphs. It comes with different options for how the input and output graph
/// should be typed:
///
/// - InputGraphTyping::kNone: No types are computed for the input graph.
/// - InputGraphTyping::Precise: We run a full fixpoint analysis on the input
/// graph to infer the most precise types possible (see TypeInferenceAnalysis).
///
/// - OutputGraphTyping::kNone: No types will be set for the output graph.
/// - OutputGraphTyping::PreserveFromInputGraph: Types from the input graph will
/// be preserved for the output graph. Where this is not possible (e.g. new
/// operations introduced during lowering), the output operation will be untyped.
/// - OutputGraphTyping::RefineFromInputGraph: Types from the input graph will
/// be used where they provide additional precision (e.g loop phis). For new
/// operations, the reducer reruns the typer to make sure that the output graph
/// is fully typed.
///
/// NOTE: The TypeInferenceReducer has to be the last reducer in the stack!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducer<Next> {
    pub base: UniformReducerAdapter<Next>,
    pub args: TypeInferenceReducerArgs,
    pub input_graph_types: GrowingOpIndexSidetable<Type>,
    pub output_graph_types: *mut GrowingOpIndexSidetable<Type>,
    pub table: SnapshotTable<Type>,
    pub current_block: *const Block,
    pub op_to_key_mapping: GrowingOpIndexSidetable<OptionalTypeSnapshotTableKey>,
    pub block_to_snapshot_mapping: GrowingBlockSidetableSnapshotTableSnapshot,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<Type>>,
    pub analyzer: TypeInferenceAnalysis,
}

pub type TypeInferenceReducerAssembler =
    TypeInferenceReducer<AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>>;

impl<Next: Copy> TypeInferenceReducer<Next> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        TypeInferenceAnalysis::destroy(&raw mut (*this).analyzer);
        <SnapshotTable<Type>>::destroy::<16, 16>(&raw mut (*this).table);
        UniformReducerAdapter::<Next>::destroy(this as *mut UniformReducerAdapter<Next>);
    }

    #[inline]
    pub unsafe fn construct<T: Copy>(this: *mut Self)
    where
        Next: Construct<(), (), (), (), (), ()>,
        T: GraphZone + InputGraph + OutputGraph + PhaseZone + ModifiableInputGraph,
        Self: Asm<T>,
    {
        UniformReducerAdapter::<Next>::construct::<(), (), (), (), ()>(this as *mut UniformReducerAdapter<Next>);
        (*this).args = *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::get();
        (*this).input_graph_types = GrowingOpIndexSidetable::<Type>::new(
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            <T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this)),
        );
        (*this).output_graph_types =
            Graph::operation_types_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)));
        <SnapshotTable<Type>>::construct(
            &raw mut (*this).table,
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
        );
        (*this).current_block = std::ptr::null::<Block>();
        (*this).op_to_key_mapping = GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::new(
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
        );
        (*this).block_to_snapshot_mapping = GrowingBlockSidetableSnapshotTableSnapshot::with_size(
            Graph::block_count(<T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this))) as usize,
            optional::<SnapshotTableSnapshot<Type>>::from_nullopt_t(NULLOPT),
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
        );
        (*this).predecessors =
            ZoneVector::<SnapshotTableSnapshot<Type>>::new(<T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)));
        TypeInferenceAnalysis::construct(
            &raw mut (*this).analyzer,
            <T as ModifiableInputGraph>::modifiable_input_graph(<Self as Asm<T>>::asm(this)),
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
        );
        // It is not reasonable to try to reuse input graph types if there are none.
    }

    #[inline]
    pub unsafe fn analyze<T: Copy>(this: *mut Self)
    where
        T: InputGraph,
        Self: Asm<T>,
        __policy_func_15: Construct_8<TypeInferenceReducerAnalyzeClosure<Next>>,
    {
        if matches!((*this).args.input_graph_typing, InputGraphTyping::Precise) {
            {
                let mut t = rt::room!(GrowingOpIndexSidetable<Type>);
                TypeInferenceAnalysis::run(&raw mut t, &raw mut (*this).analyzer);
                GrowingOpIndexSidetable::<Type>::assign_move(&raw mut (*this).input_graph_types, &raw mut t);
            }
            {
                rt::temp!(t, function_13);
                Tracing::print_per_operation_data(
                    ContextualVariable::<Tracing, Tracing>::get(),
                    c"Types".as_ptr(),
                    <T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this)),
                    {
                        function_13::construct::<TypeInferenceReducerAnalyzeClosure<Next>>(
                            t.p(),
                            TypeInferenceReducerAnalyzeClosure::<Next> { this_: this },
                        );
                        t.live()
                    },
                );
            }
        }
    }

    #[inline]
    pub unsafe fn get_input_graph_type(this: *mut Self, ig_index: OpIndex) -> Type {
        *GrowingOpIndexSidetable::<Type>::index(&raw mut (*this).input_graph_types, ig_index)
    }

    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: ReduceAbortCsaDcheck<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceAbortCSADcheckContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_allocate<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex
    where
        T: ReduceAllocate<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceAllocateContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_any_convert_extern<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> OpIndex
    where
        T: ReduceAnyConvertExtern<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceAnyConvertExternContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_arguments_length<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex
    where
        T: ReduceArgumentsLength<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceArgumentsLengthContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_array_atomic_rmw<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: ReduceArrayAtomicRmw<OpIndex, OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceArrayAtomicRMWContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_array_get<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex
    where
        T: ReduceArrayGet<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceArrayGetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5, args_6);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_array_length<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex
    where
        T: ReduceArrayLength<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceArrayLengthContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_array_set<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex
    where
        T: ReduceArraySet<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceArraySetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_assert_not_null<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: ReduceAssertNotNull<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceAssertNotNullContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_assume_map<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: ReduceAssumeMap<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceAssumeMapContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_rmw<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex
    where
        T: ReduceAtomicRmw<
                OpIndex,
                OpIndex,
                OptionalOpIndex,
                V,
                (),
                (),
                (),
                { OperationT::<AtomicRMWOp>::OPCODE as u8 },
                (),
                (),
                (),
                (),
                0,
            >,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceAtomicRMWContinuation::<Next>::new(this as *mut Next).reduce::<OpIndex, OpIndex, OptionalOpIndex, T, V, (), (), (), N, { OperationT::<AtomicRMWOp>::OPCODE as u8 }, (), (), (), (), 0>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_atomic_word32_pair<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex
    where
        T: ReduceAtomicWord32Pair<OpIndex, OptionalOpIndex, OptionalOpIndex, V, (), (), (), N, (), (), (), (), 0>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceAtomicWord32PairContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, T, V, (), (), (), N, (), (), (), (), 0>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex
    where
        T: ReduceBigintBinop<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceBigIntBinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_comparison<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex
    where
        T: ReduceBigintComparison<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceBigIntComparisonContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_bigint_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex
    where
        T: ReduceBigintUnary<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceBigIntUnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceBitcastWord32PairToFloat64<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_change<Ts0: Copy, Ts3: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts3,
    ) -> OpIndex
    where
        T: ReduceChange<Ts0, Ts3, Ts3, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceChangeContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, Ts3, Ts3, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_change_or_deopt<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex
    where
        T: ReduceChangeOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceChangeOrDeoptContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_check_equals_internalized_string<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceCheckEqualsInternalizedString<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index =
            UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation::<Next>::new(this as *mut Next)
                .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_check_homomorphic<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex
    where
        T: ReduceCheckHomomorphic<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceCheckHomomorphicContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maglev_type<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex
    where
        T: ReduceCheckMaglevType<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceCheckMaglevTypeContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_check_maps<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex
    where
        T: ReduceCheckMaps<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceCheckMapsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_checked_closure<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex
    where
        T: ReduceCheckedClosure<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceCheckedClosureContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_comment<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: *const i8) -> OpIndex
    where
        T: ReduceComment<V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceCommentContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_compare_maps<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: ReduceCompareMaps<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceCompareMapsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_convert<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex
    where
        T: ReduceConvert<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceConvertContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_object<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex
    where
        T: ReduceConvertJsPrimitiveToObject<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: ReduceConvertJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged_or_deopt<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex
    where
        T: ReduceConvertJsPrimitiveToUntaggedOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index =
            UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<Next>::new(this as *mut Next)
                .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5, args_6);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        T: ReduceConvertUntaggedToJsPrimitive<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex
    where
        T: ReduceConvertWordToSmiOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_dead<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: ReduceDead<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceDeadContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_break<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceDebugBreak<V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceDebugBreakContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_debug_print<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex
    where
        T: ReduceDebugPrint<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceDebugPrintContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex
    where
        T: ReduceDeoptimize<OpIndex, V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceDeoptimizeContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_deoptimize_if<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex
    where
        T: ReduceDeoptimizeIf<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceDeoptimizeIfContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_double_array_min_max<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOpKind,
    ) -> OpIndex
    where
        T: ReduceDoubleArrayMinMax<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceDoubleArrayMinMaxContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_ensure_writable_fast_elements<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceEnsureWritableFastElements<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceEnsureWritableFastElementsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_extern_convert_any<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex
    where
        T: ReduceExternConvertAny<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceExternConvertAnyContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_find_ordered_hash_entry<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex
    where
        T: ReduceFindOrderedHashEntry<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceFindOrderedHashEntryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_float64_same_value<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceFloat64SameValue<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceFloat64SameValueContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_float_is<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: ReduceFloatIs<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceFloatIsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_float_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: ReduceFloatUnary<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceFloatUnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_frame_constant<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex
    where
        T: ReduceFrameConstant<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceFrameConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: ReduceFrameState<Ts0, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceFrameStateContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceGetContinuationPreservedEmbedderData<V, (), (), (), (), (), (), (), ()>,
    {
        let index =
            UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation::<Next>::new(this as *mut Next)
                .reduce::<U, V, (), (), (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_global_get<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: *const WasmGlobal,
    ) -> OpIndex
    where
        T: ReduceGlobalGet<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceGlobalGetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_global_set<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex
    where
        T: ReduceGlobalSet<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceGlobalSetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_is_null<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: ReduceIsNull<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceIsNullContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_is_root_constant<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex
    where
        T: ReduceIsRootConstant<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceIsRootConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_js_stack_check<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: ReduceJsStackCheck<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceJSStackCheckContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load<T: Copy, U: Copy, V: Copy, const N: u8>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOpKind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex
    where
        T: ReduceLoad<V, (), (), (), { OperationT::<LoadOp>::OPCODE as u8 }, (), N, (), (), (), N>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceLoadContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), { OperationT::<LoadOp>::OPCODE as u8 }, (), N, (), (), (), N>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_data_view_element<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex
    where
        T: ReduceLoadDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceLoadDataViewElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_external_pointer<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: TagRange,
    ) -> OpIndex
    where
        T: ReduceLoadExternalPointer<OpIndex, TagRange, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceLoadExternalPointerContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, TagRange, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_field_by_index<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceLoadFieldByIndex<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceLoadFieldByIndexContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_message<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: OpIndex) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadMessage<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceLoadMessageContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_root_register<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadRootRegister<V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceLoadRootRegisterContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_argument<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceLoadStackArgument<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceLoadStackArgumentContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_stack_pointer<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadStackPointer<V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceLoadStackPointerContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_trusted_pointer<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceLoadTrustedPointer<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceLoadTrustedPointerContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_typed_element<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex
    where
        T: ReduceLoadTypedElement<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceLoadTypedElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceMajorGcForCompilerTesting<V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_make_tuple<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
    ) -> OpIndex
    where
        T: ReduceMakeTuple<Ts0, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceMakeTupleContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, T, V, (), (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_maybe_grow_fast_elements<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex
    where
        T: ReduceMaybeGrowFastElements<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceMaybeGrowFastElementsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_barrier<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: ReduceMemoryBarrier<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceMemoryBarrierContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_copy<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceMemoryCopy<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceMemoryCopyContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_memory_fill<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceMemoryFill<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceMemoryFillContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_new_arguments_elements<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex
    where
        T: ReduceNewArgumentsElements<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceNewArgumentsElementsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_new_array<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex
    where
        T: ReduceNewArray<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceNewArrayContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_new_cons_string<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceNewConsString<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceNewConsStringContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_null<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: ValueType) -> OpIndex
    where
        T: ReduceNull<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceNullContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex
    where
        T: ReduceObjectIs<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceObjectIsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_object_is_numeric_value<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: ReduceObjectIsNumericValue<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceObjectIsNumericValueContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_osr_value<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: i32) -> OpIndex
    where
        T: ReduceOsrValue<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceOsrValueContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_overflow_checked_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: ReduceOverflowCheckedUnary<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceOverflowCheckedUnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_parameter<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceParameter<V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceParameterContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_pause<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: ReducePause<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReducePauseContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_prepare_for_loop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex
    where
        T: ReducePrepareForLoop<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReducePrepareForLoopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_process_wasm_argument<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceProcessWasmArgument<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceProcessWasmArgumentContinuation::<Next>::new(this as *mut Next)
            .reduce_op_index::<T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_retain<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: OpIndex) -> OpIndex
    where
        T: ReduceRetain<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceRetainContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_return<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
    ) -> OpIndex
    where
        T: ReduceReturn<OpIndex, Vector<OpIndex>, V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceReturnContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, Vector<OpIndex>, T, V, (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_root_constant<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: RootIndex) -> OpIndex
    where
        T: ReduceRootConstant<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceRootConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_rtt_canon<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: ModuleTypeIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceRttCanon<Ts0, V, (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceRttCanonContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, U, V, (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_runtime_abort<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: AbortReason,
    ) -> OpIndex
    where
        T: ReduceRuntimeAbort<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceRuntimeAbortContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_same_value<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex
    where
        T: ReduceSameValue<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSameValueContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_select<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex
    where
        T: ReduceSelect<OpIndex, OpIndex, OpIndex, V, (), (), 0, (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSelectContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), 0, 0, (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSetContinuationPreservedEmbedderData<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index =
            UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation::<Next>::new(this as *mut Next)
                .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_set_stack_pointer<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSetStackPointer<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSetStackPointerContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_shift<Ts0: Copy, Ts1: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: ReduceShift<Ts0, Ts1, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceShiftContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, Ts1, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Binop<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_constant<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: array<u8, 16>,
    ) -> OpIndex
    where
        T: ReduceSimd128Constant<array<u8, 16>, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128ConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<array<u8, 16>, T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_extract_lane<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex
    where
        T: ReduceSimd128ExtractLane<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128ExtractLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_lane_memory<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex
    where
        T: ReduceSimd128LaneMemory<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128LaneMemoryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_pair_deinterleave<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128LoadPairDeinterleave<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: ReduceSimd128LoadTransform<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_move_lane<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex
    where
        T: ReduceSimd128MoveLane<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128MoveLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_reduce<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Reduce<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128ReduceContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_replace_lane<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex
    where
        T: ReduceSimd128ReplaceLane<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128ReplaceLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shift<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Shift<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128ShiftContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_shuffle<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex
    where
        T: ReduceSimd128Shuffle<OpIndex, array<u8, 16>, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128ShuffleContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, array<u8, 16>, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_splat<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Splat<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128SplatContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_ternary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Ternary<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128TernaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_test<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128TestOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Test<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128TestContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd128_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Unary<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd128UnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Binop<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_constant<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: array<u8, 32>,
    ) -> OpIndex
    where
        T: ReduceSimd256Constant<array<u8, 32>, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd256ConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<array<u8, 32>, T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_extract128_lane<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Extract128Lane<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256Extract128LaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256LoadTransform<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shift<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Shift<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256ShiftContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufd<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex
    where
        T: ReduceSimd256Shufd<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceSimd256ShufdContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_shufps<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Shufps<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256ShufpsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_splat<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256SplatOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Splat<V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256SplatContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_ternary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Ternary<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256TernaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Unary<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256UnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd256_unpack<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Unpack<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimd256UnpackContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_simd_pack128_to256<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimdPack128To256<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceSimdPack128To256Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_pointer_greater_than<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex
    where
        T: ReduceStackPointerGreaterThan<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStackPointerGreaterThanContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_stack_slot<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex
    where
        T: ReduceStackSlot<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStackSlotContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_static_assert<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: *const i8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStaticAssert<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceStaticAssertContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_store<T: Copy, U: Copy, V: Copy>(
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
    ) -> OpIndex
    where
        T: ReduceStore<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStoreContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_store_data_view_element<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex
    where
        T: ReduceStoreDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStoreDataViewElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_store_message<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStoreMessage<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStoreMessageContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_store_typed_element<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStoreTypedElement<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceStoreTypedElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_as_wtf16<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: OpIndex) -> OpIndex
    where
        T: ReduceStringAsWtf16<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringAsWtf16Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_at<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex
    where
        T: ReduceStringAt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringAtContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_comparison<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex
    where
        T: ReduceStringComparison<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringComparisonContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_concat<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStringConcat<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringConcatContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_from_code_point_at<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStringFromCodePointAt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringFromCodePointAtContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_index_of<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStringIndexOf<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringIndexOfContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_length<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: OpIndex) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringLength<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceStringLengthContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_or_oddball_strict_equal<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStringOrOddballStrictEqual<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_prepare_for_get_code_unit<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStringPrepareForGetCodeUnit<OpIndex, V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_slice<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStringSlice<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringSliceContinuation::<Next>::new(this as *mut Next)
            .reduce_op_index::<T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_substring<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceStringSubstring<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStringSubstringContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_atomic_rmw<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: ReduceStructAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStructAtomicRMWContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), (), ()>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_get<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex
    where
        T: ReduceStructGet<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStructGetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_struct_set<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex
    where
        T: ReduceStructSet<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceStructSetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: ReduceTaggedBitcast<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceTaggedBitcastContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_tail_call<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex
    where
        T: ReduceTailCall<OpIndex, Vector<OpIndex>, V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceTailCallContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, Vector<OpIndex>, T, V, (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_and_store_array_element<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex
    where
        T: ReduceTransitionAndStoreArrayElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index =
            UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation::<Next>::new(this as *mut Next)
                .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex
    where
        T: ReduceTransitionElementsKind<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceTransitionElementsKindContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex
    where
        T: ReduceTransitionElementsKindOrCheckMap<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index =
            UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation::<Next>::new(this as *mut Next)
                .reduce::<OpIndex, OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_trap_if<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: ReduceTrapIf<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceTrapIfContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: ReduceTruncateJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index =
            UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation::<Next>::new(this as *mut Next)
                .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex
    where
        T: ReduceTruncateJsPrimitiveToWord32OrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index =
            UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<Next>::new(this as *mut Next)
                .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_try_change<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: ReduceTryChange<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceTryChangeContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_typed_array_length<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex
    where
        T: ReduceTypedArrayLength<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceTypedArrayLengthContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_unreachable<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: ReduceUnreachable<V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceUnreachableContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_array<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex
    where
        T: ReduceWasmAllocateArray<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmAllocateArrayContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_allocate_struct<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex
    where
        T: ReduceWasmAllocateStruct<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmAllocateStructContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_fx_arg_buffer<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: ReduceWasmFxArgBuffer<V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmFXArgBufferContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>();
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_inc_coverage_counter<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: usize,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmIncCoverageCounter<V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceWasmIncCoverageCounterContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_ref_func<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: u32,
    ) -> OpIndex
    where
        T: ReduceWasmRefFunc<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmRefFuncContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_stack_check<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: ReduceWasmStackCheck<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmStackCheckContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>(args);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_trap<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OptionalOpIndex,
        args_2: TrapId,
    ) -> OpIndex
    where
        T: ReduceWasmTrap<OptionalOpIndex, V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmTrapContinuation::<Next>::new(this as *mut Next)
            .reduce::<OptionalOpIndex, T, V, (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_annotation<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: ReduceWasmTypeAnnotation<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmTypeAnnotationContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_cast<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex
    where
        T: ReduceWasmTypeCast<OpIndex, OptionalOpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmTypeCastContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, T, V, (), (), (), (), (), ()>(
                args, args_2, args_3, args_4,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_wasm_type_check<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex
    where
        T: ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWasmTypeCheckContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_weak_collection_get<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: ReduceWeakCollectionGet<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWeakCollectionGetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, T, V, (), (), (), (), (), ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word32_pair_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex
    where
        T: ReduceWord32PairBinop<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWord32PairBinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add3<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: ReduceWord64Add3<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWord64Add3Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWord64AddSub128Binop<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = UniformReducerAdapterReduceWord64AddSub128BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                    index,
                )),
                <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word64_mul_wide<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex
    where
        T: ReduceWord64MulWide<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWord64MulWideContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word_binop_deopt_on_overflow<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        T: ReduceWordBinopDeoptOnOverflow<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_word_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: ReduceWordUnary<OpIndex, V, (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = UniformReducerAdapterReduceWordUnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), (), (), ()>(args, args_2, args_3);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op =
            Graph::get_mut(<U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    <U as OutputGraph>::output_graph(<Self as Asm<U>>::asm(this)),
                    index,
                )),
                <U as GraphZone>::graph_zone(<Self as Asm<U>>::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation<Op: Copy, Continuation: Copy, T: Copy>(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()> + New<Next>,
        Op: OutputsRep,
        T: OutputGraph + GraphZone + CurrentBlock,
        Self: Asm<T>,
    {
        let og_index = <Continuation as ReduceInputGraph<Op, (), (), (), (), (), ()>>::reduce_input_graph(
            &mut <Continuation as New<Next>>::new(this as *mut Next),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Op>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type::<T>(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph::<T>(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn bind<T: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: GraphZone + OutputGraph,
        Self: Asm<T>,
        __policy_func_117: Construct_3<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
        __policy_func_169: Construct_4<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
    {
        // Seal the current block first.
        if !<SnapshotTable<Type>>::is_sealed(&raw mut (*this).table) {
            // If we bind a new block while the previous one is still unsealed, we
            // finalize it.
            let a = <SnapshotTable<Type>>::seal(&raw mut (*this).table);
            optional::<SnapshotTableSnapshot<Type>>::assign_v(
                GrowingSidetableSnapshotTableSnapshot::index(
                    &raw mut (*this).block_to_snapshot_mapping.base,
                    Block::index((*this).current_block),
                ),
                a,
            );
            (*this).current_block = std::ptr::null::<Block>();
        }
        // Collect the snapshots of all predecessors.
        ZoneVector::<SnapshotTableSnapshot<Type>>::clear(&raw mut (*this).predecessors);
        let range = Block::predecessors_iterable(new_block);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let pred = begin.deref();
            let mut pred_snapshot = *GrowingSidetableSnapshotTableSnapshot::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVector::<SnapshotTableSnapshot<Type>>::push_back(
                &raw mut (*this).predecessors,
                optional::<SnapshotTableSnapshot<Type>>::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<Type>, 0>(
            ZoneVector::<SnapshotTableSnapshot<Type>>::begin(&raw mut (*this).predecessors),
            ZoneVector::<SnapshotTableSnapshot<Type>>::end(&raw mut (*this).predecessors),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        let merge_types = TypeInferenceReducerBindClosure::<Next> { this_: this };
        <SnapshotTable<Type>>::start_new_snapshot_with_change_callback::<
            TypeInferenceReducerBindClosure<Next>,
            NoChangeCallback,
            T,
        >(
            &raw mut (*this).table,
            vector_of::<ZoneVector<SnapshotTableSnapshot<Type>>, SnapshotTableSnapshot<Type>>(
                &raw mut (*this).predecessors,
            )
            .to_snapshot_table_snapshot_vector(),
            &raw const merge_types,
            &NoChangeCallback { _empty: 0 },
        );
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::RefineFromInputGraph) {
            if Block::predecessor_count(new_block) == 1 {
                let predecessor = Block::last_predecessor(new_block);
                let terminator = Block::last_operation_ref(
                    predecessor,
                    <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
                ) as *const Operation;
                let branch = Operation::try_cast::<BranchOp, { OperationT::<BranchOp>::OPCODE as u8 }>(terminator);
                if !branch.is_null() {
                    Self::refine_types_after_branch::<T>(this, branch, new_block, (*branch).if_true == new_block);
                }
            }
        }
        (*this).current_block = new_block;
    }

    #[inline]
    pub unsafe fn refine_types_after_branch<T: Copy>(
        this: *mut Self,
        branch: *const BranchOp,
        mut new_block: *mut Block,
        mut then_branch: bool,
    ) where
        __policy_func_117: Construct_3<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
        __policy_func_169: Construct_4<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        rt::local!(refinements, BranchRefinements);
        {
            rt::temp!(t, function_3<*mut OpIndex, Type>);
            rt::temp!(t_2, function_114);
            function_3::<*mut OpIndex, Type>::construct_2::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>(
                t.p(),
                TypeInferenceReducerRefineTypesAfterBranchClosure_2::<Next> { this_: this },
            );
            BranchRefinements::construct(refinements, t.live(), {
                function_114::construct::<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>(
                    t_2.p(),
                    TypeInferenceReducerRefineTypesAfterBranchClosure::<Next> {
                        this_: this,
                        new_block: &raw mut new_block,
                        then_branch: &raw mut then_branch,
                    },
                );
                t_2.live()
            });
        }
        let _refinements = rt::guard(refinements);
        // Inspect branch condition.
        let condition = Graph::get_mut(
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
            BranchOp::condition(branch).base,
        ) as *const Operation;
        BranchRefinements::refine_types(
            refinements,
            condition,
            then_branch,
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
        );
    }

    #[inline]
    pub unsafe fn refine_operation_type(
        this: *mut Self,
        new_block: *mut Block,
        op: OpIndex,
        type_: *const Type,
        case_for_tracing: i8,
    ) {
        let mut key_opt =
            *GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(&raw mut (*this).op_to_key_mapping, op);
        // We might not have a key for this value, because we are running in a mode
        // where we don't type all operations.
        if key_opt.base.base.base.base.base.has_value() {
            <SnapshotTable<Type>>::set_type(
                &raw mut (*this).table,
                *OptionalTypeSnapshotTableKey::deref_mut(&raw mut key_opt),
                *type_,
            );
            // TODO(nicohartmann@): One could push the refined type deeper into the
            // operations.
        }
    }

    #[inline]
    pub unsafe fn refine_type_from_input_graph<T: Copy>(
        this: *mut Self,
        index: OpIndex,
        og_type: *const Type,
        ig_type: *const Type,
    ) where
        T: CurrentBlock,
        Self: Asm<T>,
    {
        // Refinement should happen when we just lowered the corresponding
        // operation, so we should be at the point where the operation is defined
        // (e.g. not in a refinement after a branch). So the current block must
        // contain the operation.
        Self::refine_operation_type(
            this,
            <T as CurrentBlock>::current_block(<Self as Asm<T>>::asm(this)),
            index,
            ig_type,
            b'I' as i8,
        );
    }

    #[inline]
    pub unsafe fn get_type_or_invalid(this: *mut Self, index: OpIndex) -> Type {
        let mut key =
            *GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(&raw mut (*this).op_to_key_mapping, index);
        if key.to_bool() {
            return *<SnapshotTable<Type>>::get(
                &raw const (*this).table,
                *OptionalTypeSnapshotTableKey::deref_mut(&raw mut key),
            );
        }
        Type::invalid()
    }

    #[inline]
    pub unsafe fn get_tuple_type<T: Copy>(this: *mut Self, tuple: *const MakeTupleOp) -> Type
    where
        T: GraphZone + OutputGraph,
        Self: Asm<T>,
    {
        rt::object!(SmallVector<Type, 4>, tuple_types = <SmallVector<Type, 4>>::construct_5());
        let range = OperationT::<MakeTupleOp>::inputs_const(tuple as *const OperationT<MakeTupleOp>);
        for input in rt::values(range.begin(), range.end()) {
            <SmallVector<Type, 4>>::push_back(tuple_types, Self::get_type::<T>(this, input));
        }
        TupleType::tuple(
            vector_of::<SmallVector<Type, 4>, Type>(tuple_types),
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
        )
        .base
    }

    #[inline]
    pub unsafe fn get_type<T: Copy>(this: *mut Self, index: OpIndex) -> Type
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        let type_ = Self::get_type_or_invalid(this, index);
        if Type::is_invalid(&raw const type_) {
            let op = Graph::get_mut(<T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)), index)
                as *const Operation;
            if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(op) {
                return Self::get_tuple_type::<T>(this, Operation::cast_const::<MakeTupleOp>(op));
            } else {
                return Typer::type_for_representation_vector(
                    Operation::outputs_rep(op),
                    <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
                );
            }
        }
        type_
    }

    #[inline]
    pub unsafe fn set_type(
        this: *mut Self,
        index: OpIndex,
        result_type: *const Type,
        is_fallback_for_unsupported_operation: bool,
    ) {
        let mut key_opt =
            *GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(&raw mut (*this).op_to_key_mapping, index);
        if key_opt.to_bool() {
            <SnapshotTable<Type>>::set_type(
                &raw mut (*this).table,
                *OptionalTypeSnapshotTableKey::deref_mut(&raw mut key_opt),
                *result_type,
            );
            let to = GrowingOpIndexSidetable::<Type>::index((*this).output_graph_types, index);
            *to = *result_type;
        } else {
            let key = <SnapshotTable<Type>>::new_key_2::<16>(&raw mut (*this).table, Type::none());
            OptionalTypeSnapshotTableKey::assign_v(
                GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(
                    &raw mut (*this).op_to_key_mapping,
                    index,
                ),
                key,
            );
            <SnapshotTable<Type>>::set_type(&raw mut (*this).table, key, *result_type);
            let to = GrowingOpIndexSidetable::<Type>::index((*this).output_graph_types, index);
            *to = *result_type;
        }
        if is_fallback_for_unsupported_operation {
            // TODO(nicohartmann@): Remove the fallback case once all operations are
            // supported.
        }
    }

    #[inline]
    pub unsafe fn needs_typing(this: *const Self, index: OpIndex) -> bool {
        index.valid() && matches!((*this).args.output_graph_typing, OutputGraphTyping::RefineFromInputGraph)
    }
}

impl<Next: Copy> Destroy for TypeInferenceReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TypeInferenceReducer::<Next>::destroy(this) }
}

impl TypeInferenceReducerAssembler {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerAssertTypesReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceBranchContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce_word32(args, args_2, args_3, args_4)
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceCallContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce_3(args, args_2, args_3, args_4, args_5)
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_2(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceCallContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce_2(args, args_2, args_3, args_4, args_5)
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin(this: *mut Self) -> OpIndex {
        let index = UniformReducerAdapterReduceCatchBlockBeginContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce::<ReducerBase<GraphEmitterAssertTypesReducer>>()
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceFastApiCallContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce_op_index(args, args_2, args_3, args_4, args_5, args_6);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceGenericBinopContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce::<V<Any>, ReducerBase<GraphEmitterAssertTypesReducer>, (), ()>(
            args, args_2, args_3, args_4, args_5, args_6,
        )
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceGenericUnopContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce::<V<Any>, ReducerBase<GraphEmitterAssertTypesReducer>, (), ()>(args, args_2, args_3, args_4, args_5)
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let index = UniformReducerAdapterReduceGotoContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce::<ReducerBase<GraphEmitterAssertTypesReducer>, (), (), ()>(args, args_2)
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field(
        this: *mut Self,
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
        let index = UniformReducerAdapterReduceLoadDictionaryFieldContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce::<OpIndex, OpIndex, OpIndex, OpIndex, V<Any>, ReducerBase<GraphEmitterAssertTypesReducer>, (), 0, ()>(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceStringLocaleCompareIntlContinuationAssertTypesReducer::new(this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, V<Any>, ReducerBase<GraphEmitterAssertTypesReducer>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7).base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceStringToCaseIntlContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce::<OpIndex, OpIndex, OpIndex, V<Any>, ReducerBase<GraphEmitterAssertTypesReducer>, (), ()>(
            args, args_2, args_3, args_4, args_5,
        )
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceSwitchContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce_word32(args, args_2, args_3, args_4)
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceToNumberOrNumericContinuationAssertTypesReducer::new(
            this as *mut AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
        )
        .reduce::<V<Any>, ReducerBase<GraphEmitterAssertTypesReducer>, (), ()>(args, args_2, args_3, args_4, args_5)
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerAssertTypesReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let index = ReducerBase::<GraphEmitterAssertTypesReducer>::reduce_pending_loop_phi_2(
            this as *mut ReducerBase<GraphEmitterAssertTypesReducer>,
            first,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        // There is not much we can do for pending loop phis, because we don't know
        // the type of the backedge yet, so we have to assume maximal type. If we
        // run with a typed input graph, we can refine this type using the input
        // graph's type (see ReduceInputGraphOperation).
        Self::set_type(this, index, &Typer::type_for_representation(rep), false);
        index
    }

    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        let index = ReducerBase::<GraphEmitterAssertTypesReducer>::reduce_phi_2(
            this as *mut ReducerBase<GraphEmitterAssertTypesReducer>,
            inputs,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let mut type_ = Type::none();
        for input in rt::values(inputs.begin(), inputs.end()) {
            type_ = Type::least_upper_bound(
                &raw const type_,
                &Self::get_type::<AssemblerAssertTypesReducer>(this, input),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
        }
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_constant(this: *mut Self, kind: ConstantOpKind, value: ConstantOpStorage) -> OpIndex {
        let index = GraphEmitterAssertTypesReducer::reduce_constant_2::<ConstantOpStorage>(
            this as *mut GraphEmitterAssertTypesReducer,
            kind,
            value,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_constant(kind, value);
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        let index = GraphEmitterAssertTypesReducer::reduce_comparison_2::<Any, RegisterRepresentation>(
            this as *mut GraphEmitterAssertTypesReducer,
            left,
            right,
            kind,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return V::from_op_index(index);
        }
        let type_ = Typer::type_comparison(
            &Self::get_type::<AssemblerAssertTypesReducer>(this, left.base),
            &Self::get_type::<AssemblerAssertTypesReducer>(this, right.base),
            rep,
            kind,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        V::from_op_index(index)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, input: V<Any>, idx: u16, rep: RegisterRepresentation) -> V<Any> {
        let index = V::<Any>::from_op_index(GraphEmitterAssertTypesReducer::reduce_projection_args(
            this as *mut GraphEmitterAssertTypesReducer,
            input,
            idx,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_projection(&Self::get_type::<AssemblerAssertTypesReducer>(this, input.base), idx);
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        let index = V::<UntaggedUnionWord32>::from_op_index(GraphEmitterAssertTypesReducer::reduce_word_binop_args::<
            UntaggedUnionWord32,
        >(
            this as *mut GraphEmitterAssertTypesReducer,
            left,
            right,
            kind,
            rep,
        ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_word_binop(
            Self::get_type::<AssemblerAssertTypesReducer>(this, left.base),
            Self::get_type::<AssemblerAssertTypesReducer>(this, right.base),
            kind,
            rep,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> OpIndex {
        let index = GraphEmitterAssertTypesReducer::reduce_overflow_checked_binop_args::<UntaggedUnionWord32>(
            this as *mut GraphEmitterAssertTypesReducer,
            left,
            right,
            kind,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_overflow_checked_binop(
            &Self::get_type::<AssemblerAssertTypesReducer>(this, left.base),
            &Self::get_type::<AssemblerAssertTypesReducer>(this, right.base),
            kind,
            rep,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        left: V<UntaggedUnionFloat32>,
        right: V<UntaggedUnionFloat32>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<UntaggedUnionFloat32> {
        let index =
            V::<UntaggedUnionFloat32>::from_op_index(GraphEmitterAssertTypesReducer::reduce_float_binop_args::<
                UntaggedUnionFloat32,
            >(
                this as *mut GraphEmitterAssertTypesReducer,
                left,
                right,
                kind,
                rep,
            ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_float_binop(
            Self::get_type::<AssemblerAssertTypesReducer>(this, left.base),
            Self::get_type::<AssemblerAssertTypesReducer>(this, right.base),
            kind,
            rep,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of(
        this: *mut Self,
        input: OpIndex,
        rep: RegisterRepresentation,
        type_: Type,
        successful: bool,
    ) -> OpIndex {
        let input_type = Self::get_type::<AssemblerAssertTypesReducer>(this, input);
        if Type::is_subtype_of(&raw const input_type, &raw const type_) {
            let index = GraphEmitterAssertTypesReducer::reduce_check_turboshaft_type_of(
                this as *mut GraphEmitterAssertTypesReducer,
                input,
                rep,
                type_,
                true,
            );
            return index;
        }
        if successful {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                v8_fatal(
                    c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            Type::to_string(t.p(), &raw const type_);
                            t.live()
                        }),
                        input.id(),
                        <basic_string<i8>>::c_str({
                            Operation::to_string(
                                t_2.p(),
                                Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), input),
                            );
                            t_2.live()
                        })
                    ),
                )
            }
        }
        let index = GraphEmitterAssertTypesReducer::reduce_check_turboshaft_type_of(
            this as *mut GraphEmitterAssertTypesReducer,
            input,
            rep,
            type_,
            successful,
        );
        index
    }

    #[inline]
    pub unsafe fn remove_last(this: *mut Self, index_of_last_operation: OpIndex) {
        if (*GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(
            &raw mut (*this).op_to_key_mapping,
            index_of_last_operation,
        ))
        .to_bool()
        {
            let a = NULLOPT;
            OptionalTypeSnapshotTableKey::assign(
                GrowingOpIndexSidetable::<OptionalTypeSnapshotTableKey>::index(
                    &raw mut (*this).op_to_key_mapping,
                    index_of_last_operation,
                ),
                a,
            );
            *GrowingOpIndexSidetable::<Type>::index((*this).output_graph_types, index_of_last_operation) =
                Type::invalid();
        }
        ReducerBase::<GraphEmitterAssertTypesReducer>::remove_last(
            this as *mut ReducerBase<GraphEmitterAssertTypesReducer>,
            index_of_last_operation,
        );
    }
}

impl TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerTypedOptimizationsReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceBranchContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<V<WordWithBits<32>>, AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceCallContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<Vector<OpIndex>, AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_catch_block_begin(this: *mut Self) -> OpIndex {
        let index = UniformReducerAdapterReduceCatchBlockBeginContinuation::<
            EmitProjectionReducerTypedOptimizationsReducer,
        >::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer)
        .reduce_2()
        .base;
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_fast_api_call(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceFastApiCallContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<OpIndex, Vector<OpIndex>, AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4, args_5, args_6);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_binop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceGenericBinopContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<OpIndex, UniformReducerAdapterTypedOptimizationsReducer, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4, args_5, args_6);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_generic_unop(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceGenericUnopContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<OpIndex, UniformReducerAdapterTypedOptimizationsReducer, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let index = UniformReducerAdapterReduceGotoContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce_2::<AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_load_dictionary_field(
        this: *mut Self,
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
        let index = UniformReducerAdapterReduceLoadDictionaryFieldContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapterTypedOptimizationsReducer, EmitProjectionReducerTypedOptimizationsReducer, 0, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_locale_compare_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceStringLocaleCompareIntlContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapterTypedOptimizationsReducer, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_string_to_case_intl(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceStringToCaseIntlContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapterTypedOptimizationsReducer, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_switch(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceSwitchContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<V<WordWithBits<32>>, AssemblerOpInterface<ReducerBase<GraphEmitterTypedOptimizationsReducer>>, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_operation_to_number_or_numeric(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        let index = UniformReducerAdapterReduceToNumberOrNumericContinuation::<EmitProjectionReducerTypedOptimizationsReducer>::new(this as *mut EmitProjectionReducerTypedOptimizationsReducer).reduce::<OpIndex, UniformReducerAdapterTypedOptimizationsReducer, EmitProjectionReducerTypedOptimizationsReducer, ()>(args, args_2, args_3, args_4, args_5);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
            as *const Operation;
        if can_be_typed::<Operation>(op) {
            let type_ = Typer::type_for_representation_vector(
                Operation::outputs_rep(Graph::get_mut(
                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                    index,
                )),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
            Self::set_type(this, index, &raw const type_, true);
        }
        index
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let index = UniformReducerAdapterTypedOptimizationsReducer::reduce_pending_loop_phi::<
            EmitProjectionReducerTypedOptimizationsReducer,
            (),
            (),
        >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, first, rep);
        if !Self::needs_typing(this, index) {
            return index;
        }
        // There is not much we can do for pending loop phis, because we don't know
        // the type of the backedge yet, so we have to assume maximal type. If we
        // run with a typed input graph, we can refine this type using the input
        // graph's type (see ReduceInputGraphOperation).
        Self::set_type(this, index, &Typer::type_for_representation(rep), false);
        index
    }

    #[inline]
    pub unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        let index = UniformReducerAdapterTypedOptimizationsReducer::reduce_phi::<
            EmitProjectionReducerTypedOptimizationsReducer,
            (),
            (),
        >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, inputs, rep);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let mut type_ = Type::none();
        for input in rt::values(inputs.begin(), inputs.end()) {
            type_ = Type::least_upper_bound(
                &raw const type_,
                &Self::get_type::<AssemblerTypedOptimizationsReducer>(this, input),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
        }
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_constant(this: *mut Self, kind: ConstantOpKind, value: ConstantOpStorage) -> OpIndex {
        let index = UniformReducerAdapterTypedOptimizationsReducer::reduce_constant::<
            ConstantOpStorage,
            EmitProjectionReducerTypedOptimizationsReducer,
            (),
        >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, kind, value);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_constant(kind, value);
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        let index = UniformReducerAdapterTypedOptimizationsReducer::reduce_comparison::<
            V<Any>,
            RegisterRepresentation,
            EmitProjectionReducerTypedOptimizationsReducer,
            (),
        >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, left, right, kind, rep);
        if !Self::needs_typing(this, index) {
            return V::from_op_index(index);
        }
        let type_ = Typer::type_comparison(
            &Self::get_type::<AssemblerTypedOptimizationsReducer>(this, left.base),
            &Self::get_type::<AssemblerTypedOptimizationsReducer>(this, right.base),
            rep,
            kind,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        V::from_op_index(index)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, input: V<Any>, idx: u16, rep: RegisterRepresentation) -> V<Any> {
        let index =
            V::<Any>::from_op_index(UniformReducerAdapterTypedOptimizationsReducer::reduce_projection::<
                V<Any>,
                EmitProjectionReducerTypedOptimizationsReducer,
                (),
            >(
                this as *mut UniformReducerAdapterTypedOptimizationsReducer, input, idx, rep
            ));
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ =
            Typer::type_projection(&Self::get_type::<AssemblerTypedOptimizationsReducer>(this, input.base), idx);
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        let index = V::<UntaggedUnionWord32>::from_op_index(
            UniformReducerAdapterTypedOptimizationsReducer::reduce_word_binop::<
                V<UntaggedUnionWord32>,
                EmitProjectionReducerTypedOptimizationsReducer,
                (),
            >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, left, right, kind, rep),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_word_binop(
            Self::get_type::<AssemblerTypedOptimizationsReducer>(this, left.base),
            Self::get_type::<AssemblerTypedOptimizationsReducer>(this, right.base),
            kind,
            rep,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> OpIndex {
        let index = UniformReducerAdapterTypedOptimizationsReducer::reduce_overflow_checked_binop::<
            V<UntaggedUnionWord32>,
            EmitProjectionReducerTypedOptimizationsReducer,
            (),
        >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, left, right, kind, rep);
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_overflow_checked_binop(
            &Self::get_type::<AssemblerTypedOptimizationsReducer>(this, left.base),
            &Self::get_type::<AssemblerTypedOptimizationsReducer>(this, right.base),
            kind,
            rep,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        left: V<UntaggedUnionFloat32>,
        right: V<UntaggedUnionFloat32>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<UntaggedUnionFloat32> {
        let index = V::<UntaggedUnionFloat32>::from_op_index(
            UniformReducerAdapterTypedOptimizationsReducer::reduce_float_binop::<
                V<UntaggedUnionFloat32>,
                EmitProjectionReducerTypedOptimizationsReducer,
                (),
            >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, left, right, kind, rep),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_float_binop(
            Self::get_type::<AssemblerTypedOptimizationsReducer>(this, left.base),
            Self::get_type::<AssemblerTypedOptimizationsReducer>(this, right.base),
            kind,
            rep,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_check_turboshaft_type_of(
        this: *mut Self,
        input: OpIndex,
        rep: RegisterRepresentation,
        type_: Type,
        successful: bool,
    ) -> OpIndex {
        let input_type = Self::get_type::<AssemblerTypedOptimizationsReducer>(this, input);
        if Type::is_subtype_of(&raw const input_type, &raw const type_) {
            let index =
                UniformReducerAdapterTypedOptimizationsReducer::reduce_check_turboshaft_type_of::<
                    EmitProjectionReducerTypedOptimizationsReducer,
                    (),
                >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, input, rep, type_, true);
            return index;
        }
        if successful {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                v8_fatal(
                    c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                    rt::va!(
                        <basic_string<i8>>::c_str({
                            Type::to_string(t.p(), &raw const type_);
                            t.live()
                        }),
                        input.id(),
                        <basic_string<i8>>::c_str({
                            Operation::to_string(
                                t_2.p(),
                                Graph::get_mut(
                                    AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)),
                                    input,
                                ),
                            );
                            t_2.live()
                        })
                    ),
                )
            }
        }
        let index =
            UniformReducerAdapterTypedOptimizationsReducer::reduce_check_turboshaft_type_of::<
                EmitProjectionReducerTypedOptimizationsReducer,
                (),
            >(this as *mut UniformReducerAdapterTypedOptimizationsReducer, input, rep, type_, successful);
        index
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerAnalyzeClosure<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
}

impl<Next: Copy> TypeInferenceReducerAnalyzeClosure<Next> {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        let type_ = *GrowingOpIndexSidetable::<Type>::index(&raw mut (*(*this).this_).input_graph_types, index);
        if !Type::is_invalid(&raw const type_) && !Type::is_none(&raw const type_) {
            Type::print_to(&raw const type_, stream);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerBindClosure<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
}

impl<Next: Copy> TypeInferenceReducerBindClosure<Next> {
    #[inline]
    pub unsafe fn call<T: Copy>(
        this: *const Self,
        p1: SnapshotTableKey<Type, NoKeyData>,
        predecessors: ConstVector<Type>,
    ) -> Type
    where
        T: GraphZone,
        TypeInferenceReducer<Next>: Asm<T>,
    {
        let mut result_type = *predecessors.index(0);
        for i in 1..predecessors.size() {
            result_type = Type::least_upper_bound(
                &raw const result_type,
                predecessors.index(i),
                <T as GraphZone>::graph_zone(<TypeInferenceReducer<Next> as Asm<T>>::asm((*this).this_)),
            );
        }
        result_type
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
}

impl<Next: Copy> TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next> {
    #[inline]
    pub unsafe fn call<T: Copy>(this: *const Self, index: OpIndex) -> Type
    where
        T: OutputGraph + GraphZone,
        TypeInferenceReducer<Next>: Asm<T>,
    {
        TypeInferenceReducer::<Next>::get_type::<T>((*this).this_, index)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerRefineTypesAfterBranchClosure<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
    pub new_block: *mut *mut Block,
    pub then_branch: *mut bool,
}

impl<Next: Copy> TypeInferenceReducerRefineTypesAfterBranchClosure<Next> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceReducer::<Next>::refine_operation_type(
            (*this).this_,
            *(*this).new_block,
            index,
            refined_type,
            if *(*this).then_branch { b'T' as i8 } else { b'F' as i8 },
        );
    }
}

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

impl Asm<AssemblerAssertTypesReducer> for TypeInferenceReducerAssembler {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer { TypeInferenceReducerAssembler::asm(this) }
}

impl Asm<AssemblerTypedOptimizationsReducer> for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer> {
    #[inline(always)]
    unsafe fn asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::asm(this)
    }
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    Next: Construct<(), (), (), (), (), ()>,
    T: GraphZone + InputGraph + OutputGraph + PhaseZone + ModifiableInputGraph,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TypeInferenceReducer::<Next>::construct::<T>(this) }
}

pub type TypeInferenceReducerAnalyzeClosureAssembler =
    TypeInferenceReducerAnalyzeClosure<AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>>;

impl<Next: Copy> Call<*mut basic_ostream, *const Graph, OpIndex, bool> for TypeInferenceReducerAnalyzeClosure<Next> {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut basic_ostream, graph: *const Graph, index: OpIndex) -> bool {
        TypeInferenceReducerAnalyzeClosure::<Next>::call(this, stream, graph, index)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_79<OpIndex, UniformReducerAdapterReduceAbortCSADcheckContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceAbortCsaDcheck<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_abort_csa_dcheck::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_12<OpIndex, UniformReducerAdapterReduceAllocateContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceAllocate<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_allocate::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_129<OpIndex, UniformReducerAdapterReduceAnyConvertExternContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceAnyConvertExtern<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: StrongAlias<SharedFlagTag, bool>,
        args_3: bool,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_any_convert_extern::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_13<UniformReducerAdapterReduceArgumentsLengthContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceArgumentsLength<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_arguments_length::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_130<
        OpIndex,
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceArrayAtomicRMWContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceArrayAtomicRmw<OpIndex, OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: StrongAlias<SharedFlagTag, bool>,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_array_atomic_rmw::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_131<OpIndex, OpIndex, UniformReducerAdapterReduceArrayGetContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceArrayGet<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_array_get::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_132<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceArrayLengthContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceArrayLength<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: StrongAlias<SharedFlagTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_array_length::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_133<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceArraySetContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceArraySet<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: StrongAlias<SharedFlagTag, bool>,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_array_set::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_134<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceAssertNotNullContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceAssertNotNull<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_assert_not_null::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_117<OpIndex, UniformReducerAdapterReduceAssumeMapContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceAssumeMap<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_assume_map::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, const N: u8>
    ReduceOperation_80<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceAtomicRMWContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
        N,
        0,
    > for TypeInferenceReducer<Next>
where
    T: ReduceAtomicRmw<
            OpIndex,
            OpIndex,
            OptionalOpIndex,
            V,
            (),
            (),
            (),
            { OperationT::<AtomicRMWOp>::OPCODE as u8 },
            (),
            (),
            (),
            (),
            0,
        >,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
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
        TypeInferenceReducer::<Next>::reduce_operation_atomic_rmw::<T, U, V, N>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, const N: u8>
    ReduceOperation_81<
        OpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceAtomicWord32PairContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
        N,
        0,
    > for TypeInferenceReducer<Next>
where
    T: ReduceAtomicWord32Pair<OpIndex, OptionalOpIndex, OptionalOpIndex, V, (), (), (), N, (), (), (), (), 0>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOpKind,
        args_8: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_atomic_word32_pair::<T, U, V, N>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_14<OpIndex, OpIndex, UniformReducerAdapterReduceBigIntBinopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceBigintBinop<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_bigint_binop::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_15<OpIndex, UniformReducerAdapterReduceBigIntComparisonContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceBigintComparison<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_bigint_comparison::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_16<OpIndex, UniformReducerAdapterReduceBigIntUnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceBigintUnary<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_bigint_unary::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_82<
        OpIndex,
        UniformReducerAdapterReduceBitcastWord32PairToFloat64Continuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceBitcastWord32PairToFloat64<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_bitcast_word32_pair_to_float64::<T, U, V>(this, args, args_2)
    }
}

impl ReduceOperation_3<V<WordWithBits<32>>, UniformReducerAdapterReduceBranchContinuationAssertTypesReducer, ()>
    for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_branch(this, args, args_2, args_3, args_4)
    }
}

impl ReduceOperation<ConstVector<OpIndex>, UniformReducerAdapterReduceCallContinuationAssertTypesReducer, ()>
    for TypeInferenceReducerAssembler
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
        TypeInferenceReducerAssembler::reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface(this, args, args_2, args_3, args_4, args_5)
    }
}

impl ReduceOperation<Vector<OpIndex>, UniformReducerAdapterReduceCallContinuationAssertTypesReducer, ()>
    for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_2(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    explicit_truncation_reducer::ReduceOperation<
        UniformReducerAdapterReduceCatchBlockBeginContinuationAssertTypesReducer,
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_catch_block_begin(this)
    }
}

impl<Ts0: Copy, Ts3: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_17<Ts0, Ts3, Ts3, UniformReducerAdapterReduceChangeContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceChange<Ts0, Ts3, Ts3, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Ts0,
        args_2: ChangeOpKind,
        args_3: ChangeOpAssumption,
        args_4: Ts3,
        args_5: Ts3,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_change::<Ts0, Ts3, T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_18<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceChangeOrDeoptContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceChangeOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOpKind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_change_or_deopt::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_83<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceCheckEqualsInternalizedStringContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceCheckEqualsInternalizedString<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_equals_internalized_string::<T, U, V>(
            this, args, args_2, args_3,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_19<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceCheckHomomorphicContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceCheckHomomorphic<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_homomorphic::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_118<OpIndex, UniformReducerAdapterReduceCheckMaglevTypeContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceCheckMaglevType<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_maglev_type::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_20<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceCheckMapsContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceCheckMaps<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<CheckMapsFlag, u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_maps::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_84<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceCheckedClosureContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceCheckedClosure<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_checked_closure::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_85<UniformReducerAdapterReduceCommentContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceComment<V, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *const i8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_comment::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_86<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceCompareMapsContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceCompareMaps<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_compare_maps::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_87<OpIndex, UniformReducerAdapterReduceConvertContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceConvert<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_convert::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_88<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceConvertJSPrimitiveToObjectContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceConvertJsPrimitiveToObject<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_convert_js_primitive_to_object::<T, U, V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_21<
        OpIndex,
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceConvertJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_convert_js_primitive_to_untagged::<T, U, V>(
            this, args, args_2, args_3,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_22<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceConvertJsPrimitiveToUntaggedOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_convert_js_primitive_to_untagged_or_deopt::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_23<
        OpIndex,
        UniformReducerAdapterReduceConvertUntaggedToJSPrimitiveContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceConvertUntaggedToJsPrimitive<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_convert_untagged_to_js_primitive::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_24<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceConvertWordToSmiOrDeoptContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceConvertWordToSmiOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_convert_word_to_smi_or_deopt::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_135<UniformReducerAdapterReduceDeadContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceDead<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_dead::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_25<UniformReducerAdapterReduceDebugBreakContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceDebugBreak<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_debug_break::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_136<UniformReducerAdapterReduceDebugPrintContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceDebugPrint<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_debug_print::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_26<OpIndex, UniformReducerAdapterReduceDeoptimizeContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceDeoptimize<OpIndex, V, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_deoptimize::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_27<OpIndex, OpIndex, UniformReducerAdapterReduceDeoptimizeIfContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceDeoptimizeIf<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_deoptimize_if::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_89<OpIndex, UniformReducerAdapterReduceDoubleArrayMinMaxContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceDoubleArrayMinMax<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_double_array_min_max::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_28<
        OpIndex,
        UniformReducerAdapterReduceEnsureWritableFastElementsContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceEnsureWritableFastElements<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_ensure_writable_fast_elements::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_137<OpIndex, UniformReducerAdapterReduceExternConvertAnyContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceExternConvertAny<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_extern_convert_any::<T, U, V>(this, args, args_2)
    }
}

impl
    ReduceOperation_10<
        OpIndex,
        Vector<OpIndex>,
        UniformReducerAdapterReduceFastApiCallContinuationAssertTypesReducer,
        (),
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_fast_api_call(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_29<OpIndex, UniformReducerAdapterReduceFindOrderedHashEntryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFindOrderedHashEntry<OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_find_ordered_hash_entry::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_30<OpIndex, UniformReducerAdapterReduceFloat64SameValueContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFloat64SameValue<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_float64_same_value::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_31<OpIndex, UniformReducerAdapterReduceFloatIsContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFloatIs<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_float_is::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_32<OpIndex, UniformReducerAdapterReduceFloatUnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFloatUnary<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_float_unary::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_90<UniformReducerAdapterReduceFrameConstantContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFrameConstant<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_frame_constant::<T, U, V>(this, args)
    }
}

impl<Ts0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_33<Ts0, UniformReducerAdapterReduceFrameStateContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFrameState<Ts0, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation::<Ts0, T, U, V>(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_34<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceGenericBinopContinuationAssertTypesReducer,
        (),
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_generic_binop(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_35<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceGenericUnopContinuationAssertTypesReducer,
        (),
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_generic_unop(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_36<
        UniformReducerAdapterReduceGetContinuationPreservedEmbedderDataContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceGetContinuationPreservedEmbedderData<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_get_continuation_preserved_embedder_data::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_138<OpIndex, UniformReducerAdapterReduceGlobalGetContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceGlobalGet<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_global_get::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_139<OpIndex, OpIndex, UniformReducerAdapterReduceGlobalSetContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceGlobalSet<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const WasmGlobal) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_global_set::<T, U, V>(this, args, args_2, args_3)
    }
}

impl ReduceOperation_2<UniformReducerAdapterReduceGotoContinuationAssertTypesReducer, ()>
    for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_goto(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_140<OpIndex, UniformReducerAdapterReduceIsNullContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceIsNull<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_is_null::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_141<OpIndex, UniformReducerAdapterReduceIsRootConstantContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceIsRootConstant<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_is_root_constant::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_37<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceJSStackCheckContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceJsStackCheck<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_js_stack_check::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, const N: u8>
    ReduceOperation_38<UniformReducerAdapterReduceLoadContinuation<Next>, T, U, V, N, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceLoad<V, (), (), (), { OperationT::<LoadOp>::OPCODE as u8 }, (), N, (), (), (), N>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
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
        TypeInferenceReducer::<Next>::reduce_operation_load::<T, U, V, N>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_39<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadDataViewElementContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceLoadDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_data_view_element::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    ReduceOperation_4<
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadDictionaryFieldContinuationAssertTypesReducer,
        0,
        (),
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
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
        TypeInferenceReducerAssembler::reduce_operation_load_dictionary_field(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_40<
        OpIndex,
        TagRange,
        UniformReducerAdapterReduceLoadExternalPointerContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceLoadExternalPointer<OpIndex, TagRange, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: TagRange) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_external_pointer::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_41<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadFieldByIndexContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceLoadFieldByIndex<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_field_by_index::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_42<OpIndex, UniformReducerAdapterReduceLoadMessageContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceLoadMessage<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_message::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_43<UniformReducerAdapterReduceLoadRootRegisterContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceLoadRootRegister<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_root_register::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_91<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadStackArgumentContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceLoadStackArgument<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_stack_argument::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_92<UniformReducerAdapterReduceLoadStackPointerContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceLoadStackPointer<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_stack_pointer::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_93<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadTrustedPointerContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceLoadTrustedPointer<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_trusted_pointer::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_44<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadTypedElementContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceLoadTypedElement<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_typed_element::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_5<UniformReducerAdapterReduceMajorGCForCompilerTestingContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceMajorGcForCompilerTesting<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_major_gc_for_compiler_testing::<T, U, V>(this)
    }
}

impl<Ts0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_45<Ts0, UniformReducerAdapterReduceMakeTupleContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceMakeTuple<Ts0, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_make_tuple::<Ts0, T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_46<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceMaybeGrowFastElementsContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceMaybeGrowFastElements<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_maybe_grow_fast_elements::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_94<UniformReducerAdapterReduceMemoryBarrierContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceMemoryBarrier<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_memory_barrier::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_142<UniformReducerAdapterReduceMemoryCopyContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceMemoryCopy<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_memory_copy::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_143<UniformReducerAdapterReduceMemoryFillContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceMemoryFill<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_memory_fill::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_47<OpIndex, UniformReducerAdapterReduceNewArgumentsElementsContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceNewArgumentsElements<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_new_arguments_elements::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_48<OpIndex, UniformReducerAdapterReduceNewArrayContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceNewArray<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_new_array::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_49<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceNewConsStringContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceNewConsString<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_new_cons_string::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_144<UniformReducerAdapterReduceNullContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceNull<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ValueType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_null::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_50<OpIndex, UniformReducerAdapterReduceObjectIsContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceObjectIs<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: ObjectIsOpKind,
        args_3: ObjectIsOpInputAssumptions,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_object_is::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_95<OpIndex, UniformReducerAdapterReduceObjectIsNumericValueContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceObjectIsNumericValue<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_object_is_numeric_value::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_51<UniformReducerAdapterReduceOsrValueContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceOsrValue<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_osr_value::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_96<OpIndex, UniformReducerAdapterReduceOverflowCheckedUnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceOverflowCheckedUnary<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_overflow_checked_unary::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_122<UniformReducerAdapterReduceParameterContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceParameter<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_parameter::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_145<UniformReducerAdapterReducePauseContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReducePause<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_pause::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_97<OpIndex, UniformReducerAdapterReducePrepareForLoopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReducePrepareForLoop<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_prepare_for_loop::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_124<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceProcessWasmArgumentContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceProcessWasmArgument<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_process_wasm_argument::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_53<OpIndex, UniformReducerAdapterReduceRetainContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceRetain<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_retain::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_54<OpIndex, Vector<OpIndex>, UniformReducerAdapterReduceReturnContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceReturn<OpIndex, Vector<OpIndex>, V, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_return::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_146<UniformReducerAdapterReduceRootConstantContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceRootConstant<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: RootIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_root_constant::<T, U, V>(this, args)
    }
}

impl<Ts0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_187<Ts0, UniformReducerAdapterReduceRttCanonContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceRttCanon<Ts0, V, (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: ModuleTypeIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_rtt_canon::<Ts0, T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_55<UniformReducerAdapterReduceRuntimeAbortContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceRuntimeAbort<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AbortReason) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_runtime_abort::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_98<OpIndex, UniformReducerAdapterReduceSameValueContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSameValue<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_same_value::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_6<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSelectContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        0,
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSelect<OpIndex, OpIndex, OpIndex, V, (), (), 0, (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOpImplementation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_select::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_56<
        OpIndex,
        UniformReducerAdapterReduceSetContinuationPreservedEmbedderDataContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSetContinuationPreservedEmbedderData<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_set_continuation_preserved_embedder_data::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_99<OpIndex, UniformReducerAdapterReduceSetStackPointerContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSetStackPointer<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_set_stack_pointer::<T, U, V>(this, args)
    }
}

impl<Ts0: Copy, Ts1: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_57<Ts0, Ts1, UniformReducerAdapterReduceShiftContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceShift<Ts0, Ts1, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: Ts0,
        args_2: Ts1,
        args_3: ShiftOpKind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_shift::<Ts0, Ts1, T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_100<OpIndex, UniformReducerAdapterReduceSimd128BinopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Binop<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_binop::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_147<
        array<u8, 16>,
        UniformReducerAdapterReduceSimd128ConstantContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Constant<array<u8, 16>, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: array<u8, 16>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_constant::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_101<OpIndex, UniformReducerAdapterReduceSimd128ExtractLaneContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128ExtractLane<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_extract_lane::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_148<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd128LaneMemoryContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd128LaneMemory<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128LaneMemoryOpMode,
        args_5: LoadOpKind,
        args_6: LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_lane_memory::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_149<UniformReducerAdapterReduceSimd128LoadPairDeinterleaveContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128LoadPairDeinterleave<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_load_pair_deinterleave::<T, U, V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_150<OpIndex, UniformReducerAdapterReduceSimd128LoadTransformContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128LoadTransform<OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_load_transform::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_151<UniformReducerAdapterReduceSimd128MoveLaneContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128MoveLane<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
        args_5: u8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_move_lane::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_152<UniformReducerAdapterReduceSimd128ReduceContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Reduce<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_reduce::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_102<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd128ReplaceLaneContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd128ReplaceLane<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_replace_lane::<T, U, V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_103<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd128ShiftContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Shift<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_shift::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_153<
        OpIndex,
        array<u8, 16>,
        UniformReducerAdapterReduceSimd128ShuffleContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Shuffle<OpIndex, array<u8, 16>, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_shuffle::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_104<OpIndex, UniformReducerAdapterReduceSimd128SplatContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Splat<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_splat::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_105<OpIndex, UniformReducerAdapterReduceSimd128TernaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Ternary<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_ternary::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_106<OpIndex, UniformReducerAdapterReduceSimd128TestContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Test<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_test::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_107<OpIndex, UniformReducerAdapterReduceSimd128UnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Unary<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_unary::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_154<OpIndex, UniformReducerAdapterReduceSimd256BinopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Binop<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_binop::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_155<
        array<u8, 32>,
        UniformReducerAdapterReduceSimd256ConstantContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceSimd256Constant<array<u8, 32>, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: array<u8, 32>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_constant::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_156<
        OpIndex,
        UniformReducerAdapterReduceSimd256Extract128LaneContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Extract128Lane<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_extract128_lane::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_157<OpIndex, UniformReducerAdapterReduceSimd256LoadTransformContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256LoadTransform<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd256LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_load_transform::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_158<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceSimd256ShiftContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Shift<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256ShiftOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_shift::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_159<OpIndex, UniformReducerAdapterReduceSimd256ShufdContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd256Shufd<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_shufd::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_160<OpIndex, UniformReducerAdapterReduceSimd256ShufpsContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Shufps<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_shufps::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_161<UniformReducerAdapterReduceSimd256SplatContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Splat<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd256SplatOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_splat::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_162<OpIndex, UniformReducerAdapterReduceSimd256TernaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Ternary<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_ternary::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_163<OpIndex, UniformReducerAdapterReduceSimd256UnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Unary<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_unary::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_164<OpIndex, UniformReducerAdapterReduceSimd256UnpackContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Unpack<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_unpack::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_165<OpIndex, UniformReducerAdapterReduceSimdPack128To256Continuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimdPack128To256<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd_pack128_to256::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_108<
        OpIndex,
        UniformReducerAdapterReduceStackPointerGreaterThanContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStackPointerGreaterThan<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_stack_pointer_greater_than::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_109<UniformReducerAdapterReduceStackSlotContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStackSlot<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_stack_slot::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_7<OpIndex, UniformReducerAdapterReduceStaticAssertContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStaticAssert<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_static_assert::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_58<UniformReducerAdapterReduceStoreContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStore<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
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
        TypeInferenceReducer::<Next>::reduce_operation_store::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_59<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStoreDataViewElementContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStoreDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_store_data_view_element::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_60<OpIndex, OpIndex, UniformReducerAdapterReduceStoreMessageContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStoreMessage<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_store_message::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_61<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStoreTypedElementContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStoreTypedElement<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_store_typed_element::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_166<OpIndex, UniformReducerAdapterReduceStringAsWtf16Continuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStringAsWtf16<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_as_wtf16::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_62<OpIndex, OpIndex, UniformReducerAdapterReduceStringAtContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStringAt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_at::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_63<OpIndex, UniformReducerAdapterReduceStringComparisonContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStringComparison<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_comparison::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_64<OpIndex, OpIndex, UniformReducerAdapterReduceStringConcatContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStringConcat<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_concat::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_110<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringFromCodePointAtContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStringFromCodePointAt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_from_code_point_at::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_65<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringIndexOfContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStringIndexOf<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_index_of::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_66<OpIndex, UniformReducerAdapterReduceStringLengthContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringLength<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_length::<T, U, V>(this, args)
    }
}

impl
    ReduceOperation_8<
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuationAssertTypesReducer,
        (),
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_string_locale_compare_intl(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_67<
        OpIndex,
        UniformReducerAdapterReduceStringOrOddballStrictEqualContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStringOrOddballStrictEqual<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_or_oddball_strict_equal::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_167<
        OpIndex,
        UniformReducerAdapterReduceStringPrepareForGetCodeUnitContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStringPrepareForGetCodeUnit<OpIndex, V, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_prepare_for_get_code_unit::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_126<OpIndex, OpIndex, UniformReducerAdapterReduceStringSliceContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceStringSlice<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_slice::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_68<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringSubstringContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStringSubstring<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_substring::<T, U, V>(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_11<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringToCaseIntlContinuationAssertTypesReducer,
        (),
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_string_to_case_intl(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_168<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceStructAtomicRMWContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStructAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOpBinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_struct_atomic_rmw::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_169<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceStructGetContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStructGet<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional<u8>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_struct_get::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_170<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceStructSetContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceStructSet<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional<u8>,
        args_9: WriteBarrierKind,
        args_10: StructSetOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_struct_set::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl ReduceOperation_9<V<WordWithBits<32>>, UniformReducerAdapterReduceSwitchContinuationAssertTypesReducer, ()>
    for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_switch(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_69<OpIndex, UniformReducerAdapterReduceTaggedBitcastContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceTaggedBitcast<OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_tagged_bitcast::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_111<
        OpIndex,
        Vector<OpIndex>,
        UniformReducerAdapterReduceTailCallContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceTailCall<OpIndex, Vector<OpIndex>, V, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_tail_call::<T, U, V>(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_70<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceToNumberOrNumericContinuationAssertTypesReducer,
        (),
    > for TypeInferenceReducerAssembler
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_operation_to_number_or_numeric(this, args, args_2, args_3, args_4, args_5)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_71<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceTransitionAndStoreArrayElementContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceTransitionAndStoreArrayElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOpKind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_transition_and_store_array_element::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_112<
        OpIndex,
        UniformReducerAdapterReduceTransitionElementsKindContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceTransitionElementsKind<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_transition_elements_kind::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_72<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceTransitionElementsKindOrCheckMapContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceTransitionElementsKindOrCheckMap<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_transition_elements_kind_or_check_map::<T, U, V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_113<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceTrapIfContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceTrapIf<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_trap_if::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_73<
        OpIndex,
        UniformReducerAdapterReduceTruncateJSPrimitiveToUntaggedContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceTruncateJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_truncate_js_primitive_to_untagged::<T, U, V>(
            this, args, args_2, args_3,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_74<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceTruncateJsPrimitiveToWord32OrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_truncate_js_primitive_to_word32_or_deopt::<T, U, V>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_114<OpIndex, UniformReducerAdapterReduceTryChangeContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceTryChange<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_try_change::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_115<OpIndex, UniformReducerAdapterReduceTypedArrayLengthContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceTypedArrayLength<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_typed_array_length::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_75<UniformReducerAdapterReduceUnreachableContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceUnreachable<V, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_unreachable::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_171<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceWasmAllocateArrayContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceWasmAllocateArray<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const ArrayType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_allocate_array::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_172<OpIndex, UniformReducerAdapterReduceWasmAllocateStructContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmAllocateStruct<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_allocate_struct::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_173<UniformReducerAdapterReduceWasmFXArgBufferContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmFxArgBuffer<V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_fx_arg_buffer::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_174<UniformReducerAdapterReduceWasmIncCoverageCounterContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmIncCoverageCounter<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: usize) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_inc_coverage_counter::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_175<OpIndex, UniformReducerAdapterReduceWasmRefFuncContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmRefFunc<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_ref_func::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_176<UniformReducerAdapterReduceWasmStackCheckContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmStackCheck<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_stack_check::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_177<OptionalOpIndex, UniformReducerAdapterReduceWasmTrapContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmTrap<OptionalOpIndex, V, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_trap::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_178<OpIndex, UniformReducerAdapterReduceWasmTypeAnnotationContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmTypeAnnotation<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_type_annotation::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_179<
        OpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceWasmTypeCastContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceWasmTypeCast<OpIndex, OptionalOpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_type_cast::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_180<
        OpIndex,
        OptionalOpIndex,
        UniformReducerAdapterReduceWasmTypeCheckContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_type_check::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_76<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceWeakCollectionGetContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceWeakCollectionGet<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_weak_collection_get::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_116<OpIndex, UniformReducerAdapterReduceWord32PairBinopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWord32PairBinop<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word32_pair_binop::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_181<OpIndex, UniformReducerAdapterReduceWord64Add3Continuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWord64Add3<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word64_add3::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_182<OpIndex, UniformReducerAdapterReduceWord64AddSub128BinopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWord64AddSub128Binop<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word64AddSub128BinopOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word64_add_sub128_binop::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_183<OpIndex, UniformReducerAdapterReduceWord64MulWideContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWord64MulWide<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word64_mul_wide::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_77<
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceWordBinopDeoptOnOverflowContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceWordBinopDeoptOnOverflow<OpIndex, OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOpKind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word_binop_deopt_on_overflow::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_78<OpIndex, UniformReducerAdapterReduceWordUnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWordUnary<OpIndex, V, (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word_unary::<T, U, V>(this, args, args_2, args_3)
    }
}

impl
    ReduceOperation_3<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceBranchContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_branch(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    ReduceOperation<
        Vector<OpIndex>,
        UniformReducerAdapterReduceCallContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<UntaggedUnionWord64>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_call_assembler_stack_bottom_graph_emitter_reducer_base_assembler_op_interface_emit_projection_reducer(this, args, args_2, args_3, args_4, args_5)
    }
}

impl
    explicit_truncation_reducer::ReduceOperation<
        UniformReducerAdapterReduceCatchBlockBeginContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_catch_block_begin(this)
    }
}

impl
    ReduceOperation_10<
        OpIndex,
        Vector<OpIndex>,
        UniformReducerAdapterReduceFastApiCallContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: Vector<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: ConstVector<RegisterRepresentation>,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_fast_api_call(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_34<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceGenericBinopContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: GenericBinopOpKind,
        args_6: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_generic_binop(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl
    ReduceOperation_35<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceGenericUnopContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: GenericUnopOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_generic_unop(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl ReduceOperation_2<UniformReducerAdapterReduceGotoContinuation<EmitProjectionReducerTypedOptimizationsReducer>, ()>
    for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_goto(
            this, args, args_2,
        )
    }
}

impl
    ReduceOperation_4<
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceLoadDictionaryFieldContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        0,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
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
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_load_dictionary_field(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl
    ReduceOperation_8<
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringLocaleCompareIntlContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_string_locale_compare_intl(this, args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl
    ReduceOperation_11<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceStringToCaseIntlContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOpKind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_string_to_case_intl(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl
    ReduceOperation_9<
        V<WordWithBits<32>>,
        UniformReducerAdapterReduceSwitchContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_switch(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl
    ReduceOperation_70<
        OpIndex,
        OpIndex,
        OpIndex,
        UniformReducerAdapterReduceToNumberOrNumericContinuation<EmitProjectionReducerTypedOptimizationsReducer>,
        (),
    > for TypeInferenceReducer<EmitProjectionReducerTypedOptimizationsReducer>
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ObjectConversion,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        TypeInferenceReducer::<EmitProjectionReducerTypedOptimizationsReducer>::reduce_operation_to_number_or_numeric(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Op: Copy, Continuation: Copy, Next: Copy, T: Copy>
    ReduceInputGraphOperation<Op, Continuation, T, 0, (), (), (), (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    Continuation: ReduceInputGraph<Op, (), (), (), (), (), ()> + New<Next>,
    Op: OutputsRep,
    T: OutputGraph + GraphZone + CurrentBlock,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_input_graph_operation::<Op, Continuation, T>(this, ig_index, operation)
    }
}

pub type TypeInferenceReducerBindClosureAssembler =
    TypeInferenceReducerBindClosure<AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>>;

impl<Next: Copy, T: Copy> Call_2<Type, T> for TypeInferenceReducerBindClosure<Next>
where
    T: GraphZone,
    TypeInferenceReducer<Next>: Asm<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: SnapshotTableKey<Type, NoKeyData>, predecessors: ConstVector<Type>) -> Type {
        TypeInferenceReducerBindClosure::<Next>::call::<T>(this, p1, predecessors)
    }
}

pub type TypeInferenceReducerRefineTypesAfterBranchClosureAssembler =
    TypeInferenceReducerRefineTypesAfterBranchClosure_2<
        AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
    >;

impl<Next: Copy, T: Copy> minimize_command::Call<OpIndex, Type, 0, T, 0>
    for TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>
where
    T: OutputGraph + GraphZone,
    TypeInferenceReducer<Next>: Asm<T>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex) -> Type {
        TypeInferenceReducerRefineTypesAfterBranchClosure_2::<Next>::call::<T>(this, index)
    }
}

pub type TypeInferenceReducerRefineTypesAfterBranchClosureAssembler_2 =
    TypeInferenceReducerRefineTypesAfterBranchClosure<
        AssemblerOpInterface<ReducerBase<GraphEmitterAssertTypesReducer>>,
    >;

impl<Next: Copy> scope::Call<OpIndex, *const Type> for TypeInferenceReducerRefineTypesAfterBranchClosure<Next> {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceReducerRefineTypesAfterBranchClosure::<Next>::call(this, index, refined_type)
    }
}

impl ReducePendingLoopPhi for TypeInferenceReducerAssembler {
    #[inline(always)]
    unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_pending_loop_phi(this, first, rep)
    }
}

impl ReducePhi for TypeInferenceReducerAssembler {
    #[inline(always)]
    unsafe fn reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex {
        TypeInferenceReducerAssembler::reduce_phi(this, inputs, rep)
    }
}

impl RemoveLast for TypeInferenceReducerAssembler {
    #[inline(always)]
    unsafe fn remove_last(this: *mut Self, index_of_last_operation: OpIndex) {
        TypeInferenceReducerAssembler::remove_last(this, index_of_last_operation)
    }
}
