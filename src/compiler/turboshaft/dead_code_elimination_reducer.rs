// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_Block_ptr_4;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_13d8, AssemblerOpInterface_7df2, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9,
};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor_0735, GraphVisitor_d752};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::{
    DuplicationOptimizationReducer_4b8e, DuplicationOptimizationReducer_926a,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_None_};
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
    ObjectIsNumericValueOp, ObjectIsOp, Operation, OperationT_PhiOp, OsrValueOp, OverflowCheckedBinopOp,
    OverflowCheckedUnaryOp, ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp,
    ProjectionOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SelectOp,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadPairDeinterleaveOp, Simd128LoadTransformOp,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReplaceLaneOp, Simd128ShiftOp, Simd128ShuffleOp, Simd128SplatOp,
    Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp,
    Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp,
    StringComparisonOp, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOp, StructAtomicRMWOp, StructGetOp, StructSetOp, SuccessorBlocks, SwitchOp,
    TaggedBitcastOp, TailCallOp, ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp,
    WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp,
    WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word64Add3Op,
    Word64AddSub128BinopOp, Word64MulWideOp, WordBinopDeoptOnOverflowOp, WordBinopOp, WordUnaryOp,
};
use crate::src::compiler::turboshaft::sidetable::{
    FixedBlockSidetable_ControlState, FixedOpIndexSidetable_Liveness, FixedSidetable_ControlState_BlockIndex,
    SparseOpIndexSideTable_BlockIndex,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::{
    StackCheckLoweringReducer_7a47, StackCheckLoweringReducer_8c24,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer_28cc;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_15e1, UniformReducerAdapter_15e1_ReduceAbortCSADcheckContinuation,
    UniformReducerAdapter_15e1_ReduceAllocateContinuation,
    UniformReducerAdapter_15e1_ReduceAnyConvertExternContinuation,
    UniformReducerAdapter_15e1_ReduceArgumentsLengthContinuation,
    UniformReducerAdapter_15e1_ReduceArrayAtomicRMWContinuation, UniformReducerAdapter_15e1_ReduceArrayGetContinuation,
    UniformReducerAdapter_15e1_ReduceArrayLengthContinuation, UniformReducerAdapter_15e1_ReduceArraySetContinuation,
    UniformReducerAdapter_15e1_ReduceAssertNotNullContinuation, UniformReducerAdapter_15e1_ReduceAssumeMapContinuation,
    UniformReducerAdapter_15e1_ReduceAtomicRMWContinuation,
    UniformReducerAdapter_15e1_ReduceAtomicWord32PairContinuation,
    UniformReducerAdapter_15e1_ReduceBigIntBinopContinuation,
    UniformReducerAdapter_15e1_ReduceBigIntComparisonContinuation,
    UniformReducerAdapter_15e1_ReduceBigIntUnaryContinuation,
    UniformReducerAdapter_15e1_ReduceBitcastWord32PairToFloat64Continuation,
    UniformReducerAdapter_15e1_ReduceCallContinuation, UniformReducerAdapter_15e1_ReduceCatchBlockBeginContinuation,
    UniformReducerAdapter_15e1_ReduceChangeContinuation, UniformReducerAdapter_15e1_ReduceChangeOrDeoptContinuation,
    UniformReducerAdapter_15e1_ReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapter_15e1_ReduceCheckExceptionContinuation,
    UniformReducerAdapter_15e1_ReduceCheckHomomorphicContinuation,
    UniformReducerAdapter_15e1_ReduceCheckMaglevTypeContinuation,
    UniformReducerAdapter_15e1_ReduceCheckMapsContinuation,
    UniformReducerAdapter_15e1_ReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapter_15e1_ReduceCheckedClosureContinuation, UniformReducerAdapter_15e1_ReduceCommentContinuation,
    UniformReducerAdapter_15e1_ReduceCompareMapsContinuation, UniformReducerAdapter_15e1_ReduceComparisonContinuation,
    UniformReducerAdapter_15e1_ReduceConstantContinuation, UniformReducerAdapter_15e1_ReduceConvertContinuation,
    UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapter_15e1_ReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapter_15e1_ReduceConvertWordToSmiOrDeoptContinuation,
    UniformReducerAdapter_15e1_ReduceDeadContinuation, UniformReducerAdapter_15e1_ReduceDebugBreakContinuation,
    UniformReducerAdapter_15e1_ReduceDebugPrintContinuation, UniformReducerAdapter_15e1_ReduceDeoptimizeContinuation,
    UniformReducerAdapter_15e1_ReduceDeoptimizeIfContinuation, UniformReducerAdapter_15e1_ReduceDidntThrowContinuation,
    UniformReducerAdapter_15e1_ReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapter_15e1_ReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapter_15e1_ReduceExternConvertAnyContinuation,
    UniformReducerAdapter_15e1_ReduceFastApiCallContinuation,
    UniformReducerAdapter_15e1_ReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapter_15e1_ReduceFloat64SameValueContinuation,
    UniformReducerAdapter_15e1_ReduceFloatBinopContinuation, UniformReducerAdapter_15e1_ReduceFloatIsContinuation,
    UniformReducerAdapter_15e1_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_15e1_ReduceFrameConstantContinuation,
    UniformReducerAdapter_15e1_ReduceFrameStateContinuation, UniformReducerAdapter_15e1_ReduceGenericBinopContinuation,
    UniformReducerAdapter_15e1_ReduceGenericUnopContinuation,
    UniformReducerAdapter_15e1_ReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_15e1_ReduceGlobalGetContinuation, UniformReducerAdapter_15e1_ReduceGlobalSetContinuation,
    UniformReducerAdapter_15e1_ReduceIsNullContinuation, UniformReducerAdapter_15e1_ReduceIsRootConstantContinuation,
    UniformReducerAdapter_15e1_ReduceJSStackCheckContinuation, UniformReducerAdapter_15e1_ReduceLoadContinuation,
    UniformReducerAdapter_15e1_ReduceLoadDataViewElementContinuation,
    UniformReducerAdapter_15e1_ReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapter_15e1_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_15e1_ReduceLoadFieldByIndexContinuation,
    UniformReducerAdapter_15e1_ReduceLoadMessageContinuation,
    UniformReducerAdapter_15e1_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_15e1_ReduceLoadStackArgumentContinuation,
    UniformReducerAdapter_15e1_ReduceLoadStackPointerContinuation,
    UniformReducerAdapter_15e1_ReduceLoadTrustedPointerContinuation,
    UniformReducerAdapter_15e1_ReduceLoadTypedElementContinuation,
    UniformReducerAdapter_15e1_ReduceMajorGCForCompilerTestingContinuation,
    UniformReducerAdapter_15e1_ReduceMakeTupleContinuation,
    UniformReducerAdapter_15e1_ReduceMaybeGrowFastElementsContinuation,
    UniformReducerAdapter_15e1_ReduceMemoryBarrierContinuation,
    UniformReducerAdapter_15e1_ReduceMemoryCopyContinuation, UniformReducerAdapter_15e1_ReduceMemoryFillContinuation,
    UniformReducerAdapter_15e1_ReduceNewArgumentsElementsContinuation,
    UniformReducerAdapter_15e1_ReduceNewArrayContinuation, UniformReducerAdapter_15e1_ReduceNewConsStringContinuation,
    UniformReducerAdapter_15e1_ReduceNullContinuation, UniformReducerAdapter_15e1_ReduceObjectIsContinuation,
    UniformReducerAdapter_15e1_ReduceObjectIsNumericValueContinuation,
    UniformReducerAdapter_15e1_ReduceOsrValueContinuation,
    UniformReducerAdapter_15e1_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_15e1_ReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapter_15e1_ReduceParameterContinuation, UniformReducerAdapter_15e1_ReducePauseContinuation,
    UniformReducerAdapter_15e1_ReducePendingLoopPhiContinuation, UniformReducerAdapter_15e1_ReducePhiContinuation,
    UniformReducerAdapter_15e1_ReducePrepareForLoopContinuation,
    UniformReducerAdapter_15e1_ReduceProcessWasmArgumentContinuation,
    UniformReducerAdapter_15e1_ReduceProjectionContinuation, UniformReducerAdapter_15e1_ReduceRetainContinuation,
    UniformReducerAdapter_15e1_ReduceReturnContinuation, UniformReducerAdapter_15e1_ReduceRootConstantContinuation,
    UniformReducerAdapter_15e1_ReduceRttCanonContinuation, UniformReducerAdapter_15e1_ReduceRuntimeAbortContinuation,
    UniformReducerAdapter_15e1_ReduceSameValueContinuation, UniformReducerAdapter_15e1_ReduceSelectContinuation,
    UniformReducerAdapter_15e1_ReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_15e1_ReduceSetStackPointerContinuation, UniformReducerAdapter_15e1_ReduceShiftContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128BinopContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128ConstantContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128LaneMemoryContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128LoadPairDeinterleaveContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128LoadTransformContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128MoveLaneContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128ReduceContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128ReplaceLaneContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128ShiftContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128ShuffleContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128SplatContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128TernaryContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128TestContinuation,
    UniformReducerAdapter_15e1_ReduceSimd128UnaryContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256BinopContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256ConstantContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256Extract128LaneContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256LoadTransformContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256ShiftContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256ShufdContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256ShufpsContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256SplatContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256TernaryContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256UnaryContinuation,
    UniformReducerAdapter_15e1_ReduceSimd256UnpackContinuation,
    UniformReducerAdapter_15e1_ReduceSimdPack128To256Continuation,
    UniformReducerAdapter_15e1_ReduceStackPointerGreaterThanContinuation,
    UniformReducerAdapter_15e1_ReduceStackSlotContinuation, UniformReducerAdapter_15e1_ReduceStaticAssertContinuation,
    UniformReducerAdapter_15e1_ReduceStoreContinuation,
    UniformReducerAdapter_15e1_ReduceStoreDataViewElementContinuation,
    UniformReducerAdapter_15e1_ReduceStoreMessageContinuation,
    UniformReducerAdapter_15e1_ReduceStoreTypedElementContinuation,
    UniformReducerAdapter_15e1_ReduceStringAsWtf16Continuation, UniformReducerAdapter_15e1_ReduceStringAtContinuation,
    UniformReducerAdapter_15e1_ReduceStringComparisonContinuation,
    UniformReducerAdapter_15e1_ReduceStringConcatContinuation,
    UniformReducerAdapter_15e1_ReduceStringFromCodePointAtContinuation,
    UniformReducerAdapter_15e1_ReduceStringIndexOfContinuation,
    UniformReducerAdapter_15e1_ReduceStringLengthContinuation,
    UniformReducerAdapter_15e1_ReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapter_15e1_ReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapter_15e1_ReduceStringPrepareForGetCodeUnitContinuation,
    UniformReducerAdapter_15e1_ReduceStringSliceContinuation,
    UniformReducerAdapter_15e1_ReduceStringSubstringContinuation,
    UniformReducerAdapter_15e1_ReduceStringToCaseIntlContinuation,
    UniformReducerAdapter_15e1_ReduceStructAtomicRMWContinuation,
    UniformReducerAdapter_15e1_ReduceStructGetContinuation, UniformReducerAdapter_15e1_ReduceStructSetContinuation,
    UniformReducerAdapter_15e1_ReduceSwitchContinuation, UniformReducerAdapter_15e1_ReduceTaggedBitcastContinuation,
    UniformReducerAdapter_15e1_ReduceTailCallContinuation,
    UniformReducerAdapter_15e1_ReduceToNumberOrNumericContinuation,
    UniformReducerAdapter_15e1_ReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapter_15e1_ReduceTransitionElementsKindContinuation,
    UniformReducerAdapter_15e1_ReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapter_15e1_ReduceTrapIfContinuation,
    UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapter_15e1_ReduceTryChangeContinuation,
    UniformReducerAdapter_15e1_ReduceTypedArrayLengthContinuation,
    UniformReducerAdapter_15e1_ReduceUnreachableContinuation,
    UniformReducerAdapter_15e1_ReduceWasmAllocateArrayContinuation,
    UniformReducerAdapter_15e1_ReduceWasmAllocateStructContinuation,
    UniformReducerAdapter_15e1_ReduceWasmFXArgBufferContinuation,
    UniformReducerAdapter_15e1_ReduceWasmIncCoverageCounterContinuation,
    UniformReducerAdapter_15e1_ReduceWasmRefFuncContinuation,
    UniformReducerAdapter_15e1_ReduceWasmStackCheckContinuation, UniformReducerAdapter_15e1_ReduceWasmTrapContinuation,
    UniformReducerAdapter_15e1_ReduceWasmTypeAnnotationContinuation,
    UniformReducerAdapter_15e1_ReduceWasmTypeCastContinuation,
    UniformReducerAdapter_15e1_ReduceWasmTypeCheckContinuation,
    UniformReducerAdapter_15e1_ReduceWeakCollectionGetContinuation,
    UniformReducerAdapter_15e1_ReduceWord32PairBinopContinuation,
    UniformReducerAdapter_15e1_ReduceWord64Add3Continuation,
    UniformReducerAdapter_15e1_ReduceWord64AddSub128BinopContinuation,
    UniformReducerAdapter_15e1_ReduceWord64MulWideContinuation, UniformReducerAdapter_15e1_ReduceWordBinopContinuation,
    UniformReducerAdapter_15e1_ReduceWordBinopDeoptOnOverflowContinuation,
    UniformReducerAdapter_15e1_ReduceWordUnaryContinuation, UniformReducerAdapter_7866, UniformReducerAdapter_7eb0,
    UniformReducerAdapter_85da, UniformReducerAdapter_85da_ReduceAbortCSADcheckContinuation,
    UniformReducerAdapter_85da_ReduceAllocateContinuation,
    UniformReducerAdapter_85da_ReduceAnyConvertExternContinuation,
    UniformReducerAdapter_85da_ReduceArgumentsLengthContinuation,
    UniformReducerAdapter_85da_ReduceArrayAtomicRMWContinuation, UniformReducerAdapter_85da_ReduceArrayGetContinuation,
    UniformReducerAdapter_85da_ReduceArrayLengthContinuation, UniformReducerAdapter_85da_ReduceArraySetContinuation,
    UniformReducerAdapter_85da_ReduceAssertNotNullContinuation, UniformReducerAdapter_85da_ReduceAssumeMapContinuation,
    UniformReducerAdapter_85da_ReduceAtomicRMWContinuation,
    UniformReducerAdapter_85da_ReduceAtomicWord32PairContinuation,
    UniformReducerAdapter_85da_ReduceBigIntBinopContinuation,
    UniformReducerAdapter_85da_ReduceBigIntComparisonContinuation,
    UniformReducerAdapter_85da_ReduceBigIntUnaryContinuation,
    UniformReducerAdapter_85da_ReduceBitcastWord32PairToFloat64Continuation,
    UniformReducerAdapter_85da_ReduceCallContinuation, UniformReducerAdapter_85da_ReduceCatchBlockBeginContinuation,
    UniformReducerAdapter_85da_ReduceChangeContinuation, UniformReducerAdapter_85da_ReduceChangeOrDeoptContinuation,
    UniformReducerAdapter_85da_ReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapter_85da_ReduceCheckExceptionContinuation,
    UniformReducerAdapter_85da_ReduceCheckHomomorphicContinuation,
    UniformReducerAdapter_85da_ReduceCheckMaglevTypeContinuation,
    UniformReducerAdapter_85da_ReduceCheckMapsContinuation,
    UniformReducerAdapter_85da_ReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapter_85da_ReduceCheckedClosureContinuation, UniformReducerAdapter_85da_ReduceCommentContinuation,
    UniformReducerAdapter_85da_ReduceCompareMapsContinuation, UniformReducerAdapter_85da_ReduceComparisonContinuation,
    UniformReducerAdapter_85da_ReduceConstantContinuation, UniformReducerAdapter_85da_ReduceConvertContinuation,
    UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapter_85da_ReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapter_85da_ReduceConvertWordToSmiOrDeoptContinuation,
    UniformReducerAdapter_85da_ReduceDeadContinuation, UniformReducerAdapter_85da_ReduceDebugBreakContinuation,
    UniformReducerAdapter_85da_ReduceDebugPrintContinuation, UniformReducerAdapter_85da_ReduceDeoptimizeContinuation,
    UniformReducerAdapter_85da_ReduceDeoptimizeIfContinuation, UniformReducerAdapter_85da_ReduceDidntThrowContinuation,
    UniformReducerAdapter_85da_ReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapter_85da_ReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapter_85da_ReduceExternConvertAnyContinuation,
    UniformReducerAdapter_85da_ReduceFastApiCallContinuation,
    UniformReducerAdapter_85da_ReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapter_85da_ReduceFloat64SameValueContinuation,
    UniformReducerAdapter_85da_ReduceFloatBinopContinuation, UniformReducerAdapter_85da_ReduceFloatIsContinuation,
    UniformReducerAdapter_85da_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_85da_ReduceFrameConstantContinuation,
    UniformReducerAdapter_85da_ReduceFrameStateContinuation, UniformReducerAdapter_85da_ReduceGenericBinopContinuation,
    UniformReducerAdapter_85da_ReduceGenericUnopContinuation,
    UniformReducerAdapter_85da_ReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_85da_ReduceGlobalGetContinuation, UniformReducerAdapter_85da_ReduceGlobalSetContinuation,
    UniformReducerAdapter_85da_ReduceIsNullContinuation, UniformReducerAdapter_85da_ReduceIsRootConstantContinuation,
    UniformReducerAdapter_85da_ReduceJSStackCheckContinuation, UniformReducerAdapter_85da_ReduceLoadContinuation,
    UniformReducerAdapter_85da_ReduceLoadDataViewElementContinuation,
    UniformReducerAdapter_85da_ReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapter_85da_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_85da_ReduceLoadFieldByIndexContinuation,
    UniformReducerAdapter_85da_ReduceLoadMessageContinuation,
    UniformReducerAdapter_85da_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_85da_ReduceLoadStackArgumentContinuation,
    UniformReducerAdapter_85da_ReduceLoadStackPointerContinuation,
    UniformReducerAdapter_85da_ReduceLoadTrustedPointerContinuation,
    UniformReducerAdapter_85da_ReduceLoadTypedElementContinuation,
    UniformReducerAdapter_85da_ReduceMajorGCForCompilerTestingContinuation,
    UniformReducerAdapter_85da_ReduceMakeTupleContinuation,
    UniformReducerAdapter_85da_ReduceMaybeGrowFastElementsContinuation,
    UniformReducerAdapter_85da_ReduceMemoryBarrierContinuation,
    UniformReducerAdapter_85da_ReduceMemoryCopyContinuation, UniformReducerAdapter_85da_ReduceMemoryFillContinuation,
    UniformReducerAdapter_85da_ReduceNewArgumentsElementsContinuation,
    UniformReducerAdapter_85da_ReduceNewArrayContinuation, UniformReducerAdapter_85da_ReduceNewConsStringContinuation,
    UniformReducerAdapter_85da_ReduceNullContinuation, UniformReducerAdapter_85da_ReduceObjectIsContinuation,
    UniformReducerAdapter_85da_ReduceObjectIsNumericValueContinuation,
    UniformReducerAdapter_85da_ReduceOsrValueContinuation,
    UniformReducerAdapter_85da_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_85da_ReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapter_85da_ReduceParameterContinuation, UniformReducerAdapter_85da_ReducePauseContinuation,
    UniformReducerAdapter_85da_ReducePendingLoopPhiContinuation, UniformReducerAdapter_85da_ReducePhiContinuation,
    UniformReducerAdapter_85da_ReducePrepareForLoopContinuation,
    UniformReducerAdapter_85da_ReduceProcessWasmArgumentContinuation,
    UniformReducerAdapter_85da_ReduceProjectionContinuation, UniformReducerAdapter_85da_ReduceRetainContinuation,
    UniformReducerAdapter_85da_ReduceReturnContinuation, UniformReducerAdapter_85da_ReduceRootConstantContinuation,
    UniformReducerAdapter_85da_ReduceRttCanonContinuation, UniformReducerAdapter_85da_ReduceRuntimeAbortContinuation,
    UniformReducerAdapter_85da_ReduceSameValueContinuation, UniformReducerAdapter_85da_ReduceSelectContinuation,
    UniformReducerAdapter_85da_ReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_85da_ReduceSetStackPointerContinuation, UniformReducerAdapter_85da_ReduceShiftContinuation,
    UniformReducerAdapter_85da_ReduceSimd128BinopContinuation,
    UniformReducerAdapter_85da_ReduceSimd128ConstantContinuation,
    UniformReducerAdapter_85da_ReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapter_85da_ReduceSimd128LaneMemoryContinuation,
    UniformReducerAdapter_85da_ReduceSimd128LoadPairDeinterleaveContinuation,
    UniformReducerAdapter_85da_ReduceSimd128LoadTransformContinuation,
    UniformReducerAdapter_85da_ReduceSimd128MoveLaneContinuation,
    UniformReducerAdapter_85da_ReduceSimd128ReduceContinuation,
    UniformReducerAdapter_85da_ReduceSimd128ReplaceLaneContinuation,
    UniformReducerAdapter_85da_ReduceSimd128ShiftContinuation,
    UniformReducerAdapter_85da_ReduceSimd128ShuffleContinuation,
    UniformReducerAdapter_85da_ReduceSimd128SplatContinuation,
    UniformReducerAdapter_85da_ReduceSimd128TernaryContinuation,
    UniformReducerAdapter_85da_ReduceSimd128TestContinuation,
    UniformReducerAdapter_85da_ReduceSimd128UnaryContinuation,
    UniformReducerAdapter_85da_ReduceSimd256BinopContinuation,
    UniformReducerAdapter_85da_ReduceSimd256ConstantContinuation,
    UniformReducerAdapter_85da_ReduceSimd256Extract128LaneContinuation,
    UniformReducerAdapter_85da_ReduceSimd256LoadTransformContinuation,
    UniformReducerAdapter_85da_ReduceSimd256ShiftContinuation,
    UniformReducerAdapter_85da_ReduceSimd256ShufdContinuation,
    UniformReducerAdapter_85da_ReduceSimd256ShufpsContinuation,
    UniformReducerAdapter_85da_ReduceSimd256SplatContinuation,
    UniformReducerAdapter_85da_ReduceSimd256TernaryContinuation,
    UniformReducerAdapter_85da_ReduceSimd256UnaryContinuation,
    UniformReducerAdapter_85da_ReduceSimd256UnpackContinuation,
    UniformReducerAdapter_85da_ReduceSimdPack128To256Continuation,
    UniformReducerAdapter_85da_ReduceStackPointerGreaterThanContinuation,
    UniformReducerAdapter_85da_ReduceStackSlotContinuation, UniformReducerAdapter_85da_ReduceStaticAssertContinuation,
    UniformReducerAdapter_85da_ReduceStoreContinuation,
    UniformReducerAdapter_85da_ReduceStoreDataViewElementContinuation,
    UniformReducerAdapter_85da_ReduceStoreMessageContinuation,
    UniformReducerAdapter_85da_ReduceStoreTypedElementContinuation,
    UniformReducerAdapter_85da_ReduceStringAsWtf16Continuation, UniformReducerAdapter_85da_ReduceStringAtContinuation,
    UniformReducerAdapter_85da_ReduceStringComparisonContinuation,
    UniformReducerAdapter_85da_ReduceStringConcatContinuation,
    UniformReducerAdapter_85da_ReduceStringFromCodePointAtContinuation,
    UniformReducerAdapter_85da_ReduceStringIndexOfContinuation,
    UniformReducerAdapter_85da_ReduceStringLengthContinuation,
    UniformReducerAdapter_85da_ReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapter_85da_ReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapter_85da_ReduceStringPrepareForGetCodeUnitContinuation,
    UniformReducerAdapter_85da_ReduceStringSliceContinuation,
    UniformReducerAdapter_85da_ReduceStringSubstringContinuation,
    UniformReducerAdapter_85da_ReduceStringToCaseIntlContinuation,
    UniformReducerAdapter_85da_ReduceStructAtomicRMWContinuation,
    UniformReducerAdapter_85da_ReduceStructGetContinuation, UniformReducerAdapter_85da_ReduceStructSetContinuation,
    UniformReducerAdapter_85da_ReduceSwitchContinuation, UniformReducerAdapter_85da_ReduceTaggedBitcastContinuation,
    UniformReducerAdapter_85da_ReduceTailCallContinuation,
    UniformReducerAdapter_85da_ReduceToNumberOrNumericContinuation,
    UniformReducerAdapter_85da_ReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapter_85da_ReduceTransitionElementsKindContinuation,
    UniformReducerAdapter_85da_ReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapter_85da_ReduceTrapIfContinuation,
    UniformReducerAdapter_85da_ReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_85da_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapter_85da_ReduceTryChangeContinuation,
    UniformReducerAdapter_85da_ReduceTypedArrayLengthContinuation,
    UniformReducerAdapter_85da_ReduceUnreachableContinuation,
    UniformReducerAdapter_85da_ReduceWasmAllocateArrayContinuation,
    UniformReducerAdapter_85da_ReduceWasmAllocateStructContinuation,
    UniformReducerAdapter_85da_ReduceWasmFXArgBufferContinuation,
    UniformReducerAdapter_85da_ReduceWasmIncCoverageCounterContinuation,
    UniformReducerAdapter_85da_ReduceWasmRefFuncContinuation,
    UniformReducerAdapter_85da_ReduceWasmStackCheckContinuation, UniformReducerAdapter_85da_ReduceWasmTrapContinuation,
    UniformReducerAdapter_85da_ReduceWasmTypeAnnotationContinuation,
    UniformReducerAdapter_85da_ReduceWasmTypeCastContinuation,
    UniformReducerAdapter_85da_ReduceWasmTypeCheckContinuation,
    UniformReducerAdapter_85da_ReduceWeakCollectionGetContinuation,
    UniformReducerAdapter_85da_ReduceWord32PairBinopContinuation,
    UniformReducerAdapter_85da_ReduceWord64Add3Continuation,
    UniformReducerAdapter_85da_ReduceWord64AddSub128BinopContinuation,
    UniformReducerAdapter_85da_ReduceWord64MulWideContinuation, UniformReducerAdapter_85da_ReduceWordBinopContinuation,
    UniformReducerAdapter_85da_ReduceWordBinopDeoptOnOverflowContinuation,
    UniformReducerAdapter_85da_ReduceWordUnaryContinuation,
};
use crate::src::copies::base::iterator::iterator_range_OpIndexIterator;
use crate::src::copies::lib::__optional::optional::optional_FixedOpIndexSidetable_Liveness;
use crate::src::copies::lib::__utility::pair::pair_ddc6;
use crate::src::copies::lib::tuple::{tie_a287, tuple_98a2};
use crate::src::zone::zone::Zone;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlState {
    pub kind: ControlState_Kind,
    pub block: BlockIndex,
}

// Lattice:
//
//  NotEliminatable
//     /  |  \
//    B1 ... Bn
//     \  |  /
//    Unreachable
//
// We use ControlState to propagate information during the analysis about how
// branches can be rewritten. Read the values like this:
// - NotEliminatable: We cannot rewrite a branch, because we need the control
// flow (e.g. because we have seen live operations on either branch or need
// the phi at the merge).
// - Bj: Control can be rewritten to go directly to Block Bj, because all
// paths to that block are free of live operations.
// - Unreachable: This is the bottom element and it represents that we haven't
// seen anything live yet and are free to rewrite branches to any block
// reachable from the current block.
pub type ControlState_Kind = u32;
impl ControlState {
    pub const kUnreachable: ControlState_Kind = 0;
    pub const kBlock: ControlState_Kind = 1;
    pub const kNotEliminatable: ControlState_Kind = 2;

    #[inline]
    pub unsafe fn NotEliminatable() -> Self { Self::new(Self::kNotEliminatable, BlockIndex::Invalid()) }

    #[inline]
    pub unsafe fn Block(block: BlockIndex) -> Self { Self::new(Self::kBlock, block) }

    #[inline]
    pub unsafe fn Unreachable() -> Self { Self::new(Self::kUnreachable, BlockIndex::Invalid()) }

    #[inline]
    pub unsafe fn new(kind: ControlState_Kind, block: BlockIndex) -> Self { Self { kind, block } }

    #[inline]
    pub unsafe fn LeastUpperBound(lhs: Self, rhs: *const Self) -> Self {
        match lhs.kind {
            Self::kUnreachable => return *rhs,
            Self::kBlock => {
                if (*rhs).kind as i32 == Self::kUnreachable as i32 {
                    return lhs;
                }
                if (*rhs).kind as i32 == Self::kNotEliminatable as i32 {
                    return *rhs;
                }
                if lhs.block.op_eq((*rhs).block) {
                    return lhs;
                }
                return Self::NotEliminatable();
            }
            Self::kNotEliminatable => return lhs,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[inline]
pub unsafe fn op_eq(lhs: ControlState, rhs: ControlState) -> bool {
    if lhs.kind as i32 != rhs.kind as i32 {
        return false;
    }
    if lhs.kind as i32 == ControlState::kBlock as i32 {
        return lhs.block.op_eq(rhs.block);
    }
    true
}

#[inline]
pub unsafe fn op_ne(lhs: ControlState, rhs: ControlState) -> bool { !op_eq(lhs, rhs) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationState {
    pub _empty: u8,
}

// Lattice:
//
//   Live
//    |
//   Dead
//
// Describes the liveness state of an operation.
pub type OperationState_Liveness = u8;
impl OperationState {
    pub const kDead: OperationState_Liveness = 0;
    pub const kLive: OperationState_Liveness = 1;

    #[inline]
    pub unsafe fn LeastUpperBound(
        lhs: OperationState_Liveness,
        rhs: OperationState_Liveness,
    ) -> OperationState_Liveness {
        lhs | rhs
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeAnalysis {
    pub graph_: *mut Graph,
    pub liveness_: FixedOpIndexSidetable_Liveness,
    pub entry_control_state_: FixedBlockSidetable_ControlState,
    pub rewritable_branch_targets_: SparseOpIndexSideTable_BlockIndex,
    // The stack check at function entry of leaf functions can be eliminated, as
    // it is guaranteed that another stack check will be hit eventually. This flag
    // records if the current function is a leaf function.
    pub is_leaf_function_: bool,
}

impl DeadCodeAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SparseOpIndexSideTable_BlockIndex::dtor(&raw mut (*this).rewritable_branch_targets_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, phase_zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).liveness_ = FixedOpIndexSidetable_Liveness::new(
            Graph::op_id_count(graph) as usize,
            OperationState::kDead,
            phase_zone,
            graph,
        );
        (*this).entry_control_state_ = FixedBlockSidetable_ControlState::new(
            Graph::block_count(graph) as usize,
            ControlState::Unreachable(),
            phase_zone,
        );
        SparseOpIndexSideTable_BlockIndex::ctor(&raw mut (*this).rewritable_branch_targets_, phase_zone, graph);
        (*this).is_leaf_function_ = true;
    }

    #[inline]
    pub unsafe fn Run_0(ret: *mut pair_ddc6, this: *mut Self) {
        let mut unprocessed_count = Graph::block_count((*this).graph_);
        while unprocessed_count > 0 {
            let block_index = BlockIndex::new_u32(unprocessed_count.wrapping_sub(1));
            unprocessed_count = unprocessed_count.wrapping_sub(1);
            let block: *const Block = Graph::Get_BlockIndex((*this).graph_, block_index);
            Self::ProcessBlock_0(this, block, &raw mut unprocessed_count);
        }
        pair_ddc6::ctor_efe6(ret, &raw mut (*this).liveness_, &raw mut (*this).rewritable_branch_targets_);
    }

    #[inline]
    pub unsafe fn ProcessBlock_0(this: *mut Self, block: *const Block, unprocessed_count: *mut u32) {
        rt::large!(successors, SmallVector_Block_ptr_4);
        SuccessorBlocks(successors, Block::turboshaft_LastOperation_Graph_ref_const_70277(block, (*this).graph_));
        let _successors = rt::guard(successors);
        let mut control_state = ControlState::Unreachable();
        let mut i: usize = 0;
        while i < SmallVector_Block_ptr_4::size(successors) {
            let r: *const ControlState = FixedSidetable_ControlState_BlockIndex::op_index(
                &raw mut (*this).entry_control_state_.base,
                Block::index(*SmallVector_Block_ptr_4::op_index(successors, i)),
            );
            control_state = ControlState::LeastUpperBound(control_state, r);
            i = i.wrapping_add(1);
        }
        let op_range = Graph::OperationIndices((*this).graph_, block);
        let mut has_live_phis: bool = false;
        let mut it = iterator_range_OpIndexIterator::end(&raw const op_range);
        while it.op_ne(iterator_range_OpIndexIterator::begin(&raw const op_range)) {
            Graph_OpIndexIterator::op_dec(&raw mut it);
            let index: OpIndex = it.op_deref();
            let op: *const Operation = Graph::Get((*this).graph_, index);
            let mut op_state = *FixedOpIndexSidetable_Liveness::op_index(&raw mut (*this).liveness_, index);
            if !Operation::Is_DeadOp(op) {
                if Operation::Is_CallOp(op) {
                    // The function contains a call, so it's not a leaf function.
                    (*this).is_leaf_function_ = false;
                } else if Operation::Is_BranchOp(op) || Operation::Is_GotoOp(op) {
                    if op_ne(control_state, ControlState::NotEliminatable()) {
                        // If we know a target block we can rewrite into a goto.
                        if control_state.kind as i32 == ControlState::kBlock as i32 {
                            let target = control_state.block;
                            *SparseOpIndexSideTable_BlockIndex::op_index(
                                &raw mut (*this).rewritable_branch_targets_,
                                index,
                            ) = target;
                        }
                    } else {
                        // Branch is live. We cannot rewrite it.
                        op_state = OperationState::kLive;
                        SparseOpIndexSideTable_BlockIndex::remove(&raw mut (*this).rewritable_branch_targets_, index);
                    }
                } else if Operation::IsRequiredWhenUnused(op) {
                    op_state = OperationState::kLive;
                } else if Operation::Is_PhiOp(op) {
                    has_live_phis = has_live_phis || op_state == OperationState::kLive;
                    if Block::IsLoop(block) {
                        let phi: *const PhiOp = Operation::Cast_PhiOp_const(op);
                        // Check if the operation state of the input coming from the backedge
                        // changes the liveness of the phi. In that case, trigger a revisit of
                        // the loop.
                        if *FixedOpIndexSidetable_Liveness::op_index(
                            &raw mut (*this).liveness_,
                            *OperationT_PhiOp::inputs_const(phi as *const OperationT_PhiOp)
                                .op_index(PhiOp::kLoopPhiBackEdgeIndex),
                        ) < op_state
                        {
                            let backedge = Block::LastPredecessor(block);
                            // Revisit the loop by increasing the {unprocessed_count} to include
                            // all blocks of the loop.
                            *unprocessed_count = (*unprocessed_count).max(Block::index(backedge).id().wrapping_add(1));
                        }
                    }
                }
            }
            // If everything is still dead. We don't need to update anything.
            if op_state == OperationState::kDead {
                continue;
            }
            // We have a live operation.
            *FixedOpIndexSidetable_Liveness::op_index(&raw mut (*this).liveness_, index) = op_state;
            let range_1 = Operation::inputs(op);
            for input in rt::values(range_1.begin(), range_1.end()) {
                let old_input_state = *FixedOpIndexSidetable_Liveness::op_index(&raw mut (*this).liveness_, input);
                let new_input_state = OperationState::LeastUpperBound(old_input_state, op_state);
                *FixedOpIndexSidetable_Liveness::op_index(&raw mut (*this).liveness_, input) = new_input_state;
            }
            if op_state == OperationState::kLive && op_ne(control_state, ControlState::NotEliminatable()) {
                // This block has live operations, which means that we can't skip it.
                // Reset the ControlState to NotEliminatable.
                control_state = ControlState::NotEliminatable();
            }
        }
        // If this block is a merge and we don't have any live phis, it is a
        // potential target for branch redirection.
        if Block::IsMerge(block) {
            if !has_live_phis {
                if control_state.kind as i32 != ControlState::kBlock as i32 {
                    control_state = ControlState::Block(Block::index(block));
                }
            }
        } else if Block::IsLoop(block) {
            // If this is a loop, we reset the control state to avoid jumps into the
            // middle of the loop. In particular, this is required to prevent
            // introducing new backedges when blocks towards the end of the loop body
            // want to jump to a block at the beginning (past the header).
            control_state = ControlState::NotEliminatable();
            if op_ne(
                *FixedSidetable_ControlState_BlockIndex::op_index(
                    &raw mut (*this).entry_control_state_.base,
                    Block::index(block),
                ),
                control_state,
            ) {
                let backedge = Block::LastPredecessor(block);
                // Revisit the loop by increasing the {unprocessed_count} to include
                // all blocks of the loop.
                *unprocessed_count = (*unprocessed_count).max(Block::index(backedge).id().wrapping_add(1));
            }
        }
        *FixedSidetable_ControlState_BlockIndex::op_index(
            &raw mut (*this).entry_control_state_.base,
            Block::index(block),
        ) = control_state;
    }

    #[inline]
    pub unsafe fn is_leaf_function(this: *const Self) -> bool { (*this).is_leaf_function_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationReducer_0696 {
    pub base: UniformReducerAdapter_85da,
    pub liveness_: optional_FixedOpIndexSidetable_Liveness,
    pub branch_rewrite_targets_: SparseOpIndexSideTable_BlockIndex,
    pub analyzer_: DeadCodeAnalysis,
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter_85da::ctor(this as *mut UniformReducerAdapter_85da);
        (*this).liveness_ = optional_FixedOpIndexSidetable_Liveness::new();
        SparseOpIndexSideTable_BlockIndex::ctor(
            &raw mut (*this).branch_rewrite_targets_,
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)),
        );
        DeadCodeAnalysis::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_81c9::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeadCodeAnalysis::dtor(&raw mut (*this).analyzer_);
        SparseOpIndexSideTable_BlockIndex::dtor(&raw mut (*this).branch_rewrite_targets_);
        optional_FixedOpIndexSidetable_Liveness::dtor(&raw mut (*this).liveness_);
        UniformReducerAdapter_85da::dtor(this as *mut UniformReducerAdapter_85da);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationReducer_ca24 {
    pub base: UniformReducerAdapter_15e1,
    pub liveness_: optional_FixedOpIndexSidetable_Liveness,
    pub branch_rewrite_targets_: SparseOpIndexSideTable_BlockIndex,
    pub analyzer_: DeadCodeAnalysis,
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter_15e1::ctor(this as *mut UniformReducerAdapter_15e1);
        (*this).liveness_ = optional_FixedOpIndexSidetable_Liveness::new();
        SparseOpIndexSideTable_BlockIndex::ctor(
            &raw mut (*this).branch_rewrite_targets_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)),
            Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)),
        );
        DeadCodeAnalysis::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_46d9::modifiable_input_graph(Self::Asm(this)),
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm(this)),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DeadCodeAnalysis::dtor(&raw mut (*this).analyzer_);
        SparseOpIndexSideTable_BlockIndex::dtor(&raw mut (*this).branch_rewrite_targets_);
        optional_FixedOpIndexSidetable_Liveness::dtor(&raw mut (*this).liveness_);
        UniformReducerAdapter_15e1::dtor(this as *mut UniformReducerAdapter_15e1);
    }
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_81c9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_81c9
    }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_46d9 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_46d9
    }
}

impl DeadCodeEliminationReducer_0696 {
    // DeadCodeElimination can change the control flow in somewhat unexpected ways
    // (ie, a block with a single predecessor in the input graph can end up with
    // multiple predecessors in the output graph), so we prevent the CopyingPhase
    // from automatically inlining blocks with a single predecessor when we run
    // the DeadCodeEliminationReducer.
    #[inline]
    pub unsafe fn CanAutoInlineBlocksWithSinglePredecessor(this: *const Self) -> bool { false }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn CanAutoInlineBlocksWithSinglePredecessor(this: *const Self) -> bool { false }
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::temp!(t_1, pair_ddc6);
            DeadCodeAnalysis::Run_0(t_1.p(), &raw mut (*this).analyzer_);
            let a_2 = t_1.live();
            tuple_98a2::op_assign_eca1(
                &mut tie_a287(&raw mut (*this).liveness_, &raw mut (*this).branch_rewrite_targets_),
                a_2,
            )
        };
    }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn Analyze(this: *mut Self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::temp!(t_1, pair_ddc6);
            DeadCodeAnalysis::Run_0(t_1.p(), &raw mut (*this).analyzer_);
            let a_2 = t_1.live();
            tuple_98a2::op_assign_eca1(
                &mut tie_a287(&raw mut (*this).liveness_, &raw mut (*this).branch_rewrite_targets_),
                a_2,
            )
        };
        StoreStoreEliminationReducer_28cc::Analyze(this as *mut StoreStoreEliminationReducer_28cc);
    }
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        if Self::TryRewriteBranch(this, ig_index.base) {
            return V_None_::Invalid();
        }
        DuplicationOptimizationReducer_926a::ReduceInputGraphBranch(
            this as *mut DuplicationOptimizationReducer_926a,
            ig_index,
            branch,
        )
    }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn ReduceInputGraphBranch(this: *mut Self, ig_index: V_None_, branch: *const BranchOp) -> V_None_ {
        if Self::TryRewriteBranch(this, ig_index.base) {
            return V_None_::Invalid();
        }
        DuplicationOptimizationReducer_4b8e::ReduceInputGraphBranch(
            this as *mut DuplicationOptimizationReducer_4b8e,
            ig_index,
            branch,
        )
    }
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn ReduceInputGraphGoto(this: *mut Self, ig_index: V_None_, gto: *const GotoOp) -> V_None_ {
        if Self::TryRewriteBranch(this, ig_index.base) {
            return V_None_::new();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_7866::ReduceInputGraphGoto(
            this as *mut UniformReducerAdapter_7866,
            ig_index.base,
            gto,
        ))
    }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn ReduceInputGraphGoto(this: *mut Self, ig_index: V_None_, gto: *const GotoOp) -> V_None_ {
        if Self::TryRewriteBranch(this, ig_index.base) {
            return V_None_::new();
        }
        V_None_::new_OpIndex(UniformReducerAdapter_7eb0::ReduceInputGraphGoto(
            this as *mut UniformReducerAdapter_7eb0,
            ig_index.base,
            gto,
        ))
    }
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_e2c1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AbortCSADcheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceAbortCSADcheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceAbortCSADcheckContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AllocateOp_2c41(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AllocateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceAllocateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceAllocateContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_284a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceAnyConvertExternContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceAnyConvertExternContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_71de(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArgumentsLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceArgumentsLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceArgumentsLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayAtomicRMWOp_52e3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceArrayAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceArrayAtomicRMWContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayGetOp_192f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceArrayGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceArrayGetContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayLengthOp_cc0e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceArrayLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArraySetOp_a118(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArraySetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceArraySetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceArraySetContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssertNotNullOp_0fe2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssertNotNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceAssertNotNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceAssertNotNullContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssumeMapOp_20cd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssumeMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceAssumeMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceAssumeMapContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AtomicRMWOp_eb7a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceAtomicRMWContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c685(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicWord32PairOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceAtomicWord32PairContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceAtomicWord32PairContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntBinopOp_3c74(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceBigIntBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceBigIntBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0263(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceBigIntComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceBigIntComparisonContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntUnaryOp_2b2c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceBigIntUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceBigIntUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3c12(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceBitcastWord32PairToFloat64Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceBitcastWord32PairToFloat64Continuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CallOp_ReduceCallContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCallContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f039(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CatchBlockBeginOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCatchBlockBeginContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCatchBlockBeginContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOp_e439(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceChangeContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOrDeoptOp_53a7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceChangeOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceChangeOrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f5b0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCheckEqualsInternalizedStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCheckEqualsInternalizedStringContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckExceptionOp_9a97(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckExceptionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCheckExceptionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCheckExceptionContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5cd0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckHomomorphicOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCheckHomomorphicContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCheckHomomorphicContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1602(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCheckMaglevTypeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCheckMaglevTypeContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckMapsOp_c5dc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCheckMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCheckMapsContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b9d6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCheckTurboshaftTypeOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCheckTurboshaftTypeOfContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckedClosureOp_faae(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckedClosureOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCheckedClosureContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCheckedClosureContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CommentOp_6cd8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CommentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCommentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCommentContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CompareMapsOp_92d1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CompareMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceCompareMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceCompareMapsContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ComparisonOp_64ce(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceComparisonContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConstantOp_2802(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b275(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToObjectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToObjectContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ba10(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_65c1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConvertOp_6b5f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceConvertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceConvertContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_de77(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceConvertUntaggedToJSPrimitiveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_add4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceConvertWordToSmiOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceConvertWordToSmiOrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceDeadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceDeadContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugBreakOp_ecc7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugBreakOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceDebugBreakContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceDebugBreakContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugPrintOp_e33d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugPrintOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceDebugPrintContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceDebugPrintContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeIfOp_2620(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceDeoptimizeIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceDeoptimizeIfContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeOp_2d3b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceDeoptimizeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceDeoptimizeContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DidntThrowOp_6396(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DidntThrowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceDidntThrowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceDidntThrowContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9015(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceDoubleArrayMinMaxContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceDoubleArrayMinMaxContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8123(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceEnsureWritableFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceEnsureWritableFastElementsContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_983c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ExternConvertAnyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceExternConvertAnyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceExternConvertAnyContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FastApiCallOp_f9bf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FastApiCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFastApiCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFastApiCallContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_72f6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFindOrderedHashEntryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFindOrderedHashEntryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3a22(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Float64SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFloat64SameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFloat64SameValueContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatBinopOp_295b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFloatBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFloatBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatIsOp_446c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFloatIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFloatIsContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatUnaryOp_e2a4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFloatUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFloatUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameConstantOp_2009(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFrameConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFrameConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameStateOp_b580(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameStateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceFrameStateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceFrameStateContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericBinopOp_90cd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceGenericBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceGenericBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericUnopOp_f302(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericUnopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceGenericUnopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceGenericUnopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6c06(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceGetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalGetOp_b896(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceGlobalGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceGlobalGetContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalSetOp_7268(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceGlobalSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceGlobalSetContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsNullOp_0ce1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceIsNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceIsNullContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsRootConstantOp_c02e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsRootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceIsRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceIsRootConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_JSStackCheckOp_05ed(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const JSStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceJSStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceJSStackCheckContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7222(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadDataViewElementContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e061(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadDictionaryFieldContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadDictionaryFieldContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7067(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadExternalPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadExternalPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadExternalPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ea03(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadFieldByIndexContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadFieldByIndexContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadMessageOp_5661(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadMessageContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e811(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadRootRegisterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadRootRegisterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadRootRegisterContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_244d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadStackArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadStackArgumentContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8388(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadStackPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8991(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadTrustedPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadTrustedPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_adf1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceLoadTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceLoadTypedElementContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9ca0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceMajorGCForCompilerTestingContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceMajorGCForCompilerTestingContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MakeTupleOp_1c2c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MakeTupleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceMakeTupleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceMakeTupleContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4461(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceMaybeGrowFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceMaybeGrowFastElementsContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryBarrierOp_16d0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryBarrierOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceMemoryBarrierContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceMemoryBarrierContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryCopyOp_58f7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryCopyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceMemoryCopyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceMemoryCopyContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryFillOp_0731(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryFillOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceMemoryFillContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceMemoryFillContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6c3b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceNewArgumentsElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceNewArgumentsElementsContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewArrayOp_f341(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceNewArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceNewArrayContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewConsStringOp_5b16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewConsStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceNewConsStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceNewConsStringContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NullOp_ReduceNullContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceNullContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7cdc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceObjectIsNumericValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceObjectIsNumericValueContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ObjectIsOp_90e5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceObjectIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceObjectIsContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_OsrValueOp_a779(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OsrValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceOsrValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceOsrValueContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9060(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceOverflowCheckedBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceOverflowCheckedBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0d4d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceOverflowCheckedUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceOverflowCheckedUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ParameterOp_a2a2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ParameterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceParameterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceParameterContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PauseOp_ReducePauseContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PauseOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReducePauseContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReducePauseContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PendingLoopPhiOp_2c16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PendingLoopPhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReducePendingLoopPhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReducePendingLoopPhiContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PhiOp_ReducePhiContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReducePhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReducePhiContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PrepareForLoopOp_884d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PrepareForLoopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReducePrepareForLoopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReducePrepareForLoopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_af47(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceProcessWasmArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceProcessWasmArgumentContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ProjectionOp_9c0c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProjectionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceProjectionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceProjectionContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RetainOp_d430(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RetainOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceRetainContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceRetainContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ReturnOp_28b1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ReturnOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceReturnContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceReturnContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RootConstantOp_4c68(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceRootConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RttCanonOp_6fb4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RttCanonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceRttCanonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceRttCanonContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RuntimeAbortOp_8482(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RuntimeAbortOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceRuntimeAbortContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceRuntimeAbortContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SameValueOp_0eea(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSameValueContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SelectOp_30f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSelectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSelectContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1bd9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dd6f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSetStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSetStackPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceShiftContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128BinopOp_2db0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128BinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_720e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128ConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bb3c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128ExtractLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128ExtractLaneContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b5c6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128LaneMemoryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128LaneMemoryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0cc6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128LoadPairDeinterleaveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128LoadPairDeinterleaveContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8969(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128LoadTransformContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_facf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128MoveLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128MoveLaneContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ReduceOp_a976(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReduceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128ReduceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128ReduceContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f34a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128ReplaceLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128ReplaceLaneContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShiftOp_e2a3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128ShiftContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShuffleOp_8893(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShuffleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128ShuffleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128ShuffleContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128SplatOp_9459(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128SplatContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TernaryOp_7d0b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128TernaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TestOp_ed9a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TestOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128TestContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128TestContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128UnaryOp_0a0b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd128UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd128UnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256BinopOp_e5b4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256BinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_37ef(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256ConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_38a9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256Extract128LaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256Extract128LaneContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ab04(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256LoadTransformContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShiftOp_29bc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256ShiftContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufdOp_e94d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufdOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256ShufdContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256ShufdContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufpsOp_25e7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufpsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256ShufpsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256ShufpsContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256SplatOp_070f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256SplatContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256TernaryOp_c2ab(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256TernaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnaryOp_177d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256UnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnpackOp_79e4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnpackOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimd256UnpackContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimd256UnpackContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e23d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SimdPack128To256Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSimdPack128To256Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSimdPack128To256Continuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_95e7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStackPointerGreaterThanContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStackPointerGreaterThanContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StackSlotOp_3b49(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackSlotOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStackSlotContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStackSlotContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StaticAssertOp_f0b3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StaticAssertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStaticAssertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStaticAssertContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ba40(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStoreDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStoreDataViewElementContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreMessageOp_f98f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStoreMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStoreMessageContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStoreContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStoreContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b745(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStoreTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStoreTypedElementContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAsWtf16Op_2e3b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringAsWtf16Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringAsWtf16Continuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAtOp_aa56(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringAtContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_79df(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringComparisonContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringConcatOp_4513(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringConcatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringConcatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringConcatContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d7cc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringFromCodePointAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringFromCodePointAtContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringIndexOfOp_65a6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringIndexOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringIndexOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringIndexOfContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringLengthOp_1d57(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_840d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringLocaleCompareIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringLocaleCompareIntlContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b376(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringOrOddballStrictEqualContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringOrOddballStrictEqualContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3f90(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringPrepareForGetCodeUnitContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringPrepareForGetCodeUnitContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringSliceOp_7fe8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSliceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringSliceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringSliceContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_43b8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSubstringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringSubstringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringSubstringContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_97f9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStringToCaseIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStringToCaseIntlContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8b82(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStructAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStructAtomicRMWContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructGetOp_ec49(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStructGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStructGetContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructSetOp_af14(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceStructSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceStructSetContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SwitchOp_2098(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SwitchOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceSwitchContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceSwitchContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TaggedBitcastOp_ccab(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TaggedBitcastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTaggedBitcastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTaggedBitcastContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TailCallOp_ebd1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TailCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTailCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTailCallContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d119(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceToNumberOrNumericContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceToNumberOrNumericContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1a2d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTransitionAndStoreArrayElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTransitionAndStoreArrayElementContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9537(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTransitionElementsKindContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTransitionElementsKindContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8bd7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTransitionElementsKindOrCheckMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTransitionElementsKindOrCheckMapContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TrapIfOp_76bc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TrapIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTrapIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTrapIfContinuation::new(this as *mut StackCheckLoweringReducer_8c24),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8acc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTruncateJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a9f6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TryChangeOp_52f8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TryChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTryChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTryChangeContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2856(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TypedArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceTypedArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceTypedArrayLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_UnreachableOp_0a05(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const UnreachableOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceUnreachableContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceUnreachableContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_633d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmAllocateArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmAllocateArrayContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_74a0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateStructOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmAllocateStructContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmAllocateStructContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_030b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmFXArgBufferContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmFXArgBufferContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e043(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmIncCoverageCounterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmIncCoverageCounterContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmRefFuncOp_a80c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmRefFuncOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmRefFuncContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmRefFuncContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmStackCheckOp_2b9b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmStackCheckContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTrapOp_e515(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTrapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmTrapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmTrapContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5b5a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmTypeAnnotationContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmTypeAnnotationContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCastOp_f865(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmTypeCastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmTypeCastContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCheckOp_d192(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWasmTypeCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWasmTypeCheckContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1d32(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WeakCollectionGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWeakCollectionGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWeakCollectionGetContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7569(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word32PairBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWord32PairBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWord32PairBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64Add3Op_c9b1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64Add3Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWord64Add3Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWord64Add3Continuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4661(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWord64AddSub128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWord64AddSub128BinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64MulWideOp_e322(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64MulWideOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWord64MulWideContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWord64MulWideContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2317(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWordBinopDeoptOnOverflowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWordBinopDeoptOnOverflowContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordBinopOp_b3f9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWordBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWordBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordUnaryOp_084e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_85da_ReduceWordUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_85da_ReduceWordUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_8c24,
            ),
            ig_index,
            op,
        )
    }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_a614(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AbortCSADcheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAbortCSADcheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceAbortCSADcheckContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AllocateOp_6090(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AllocateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAllocateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceAllocateContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_df36(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AnyConvertExternOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAnyConvertExternContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceAnyConvertExternContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ac84(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArgumentsLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArgumentsLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceArgumentsLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayAtomicRMWOp_a6ad(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArrayAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceArrayAtomicRMWContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayGetOp_15d6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArrayGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceArrayGetContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayLengthOp_4bd4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceArrayLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArraySetOp_933a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArraySetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArraySetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceArraySetContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssertNotNullOp_bbcf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssertNotNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAssertNotNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceAssertNotNullContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssumeMapOp_c10d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssumeMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAssumeMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceAssumeMapContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AtomicRMWOp_d55b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceAtomicRMWContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_571f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicWord32PairOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAtomicWord32PairContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceAtomicWord32PairContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntBinopOp_6a70(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBigIntBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceBigIntBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_91a8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBigIntComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceBigIntComparisonContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntUnaryOp_a2ee(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBigIntUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceBigIntUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8bed(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBitcastWord32PairToFloat64Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceBitcastWord32PairToFloat64Continuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CallOp_ReduceCallContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCallContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_15f6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CatchBlockBeginOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCatchBlockBeginContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCatchBlockBeginContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOp_f177(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceChangeContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOrDeoptOp_a34f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceChangeOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceChangeOrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_43f9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckEqualsInternalizedStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCheckEqualsInternalizedStringContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckExceptionOp_0698(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckExceptionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckExceptionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCheckExceptionContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d692(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckHomomorphicOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckHomomorphicContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCheckHomomorphicContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_eba7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckMaglevTypeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCheckMaglevTypeContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckMapsOp_f33a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCheckMapsContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0f11(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckTurboshaftTypeOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCheckTurboshaftTypeOfContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckedClosureOp_d73e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckedClosureOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckedClosureContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCheckedClosureContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CommentOp_8959(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CommentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCommentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCommentContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CompareMapsOp_8efa(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CompareMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCompareMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceCompareMapsContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ComparisonOp_39f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceComparisonContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConstantOp_2f22(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_82ba(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToObjectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToObjectContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ab3e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c653(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConvertOp_7fc5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceConvertContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4da3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertUntaggedToJSPrimitiveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_12f4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertWordToSmiOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceConvertWordToSmiOrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDeadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceDeadContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugBreakOp_7799(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugBreakOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDebugBreakContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceDebugBreakContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugPrintOp_8a77(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugPrintOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDebugPrintContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceDebugPrintContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeIfOp_1444(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDeoptimizeIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceDeoptimizeIfContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeOp_9404(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDeoptimizeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceDeoptimizeContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DidntThrowOp_a9af(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DidntThrowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDidntThrowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceDidntThrowContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_eec2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDoubleArrayMinMaxContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceDoubleArrayMinMaxContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_553a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceEnsureWritableFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceEnsureWritableFastElementsContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3d0e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ExternConvertAnyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceExternConvertAnyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceExternConvertAnyContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FastApiCallOp_7cef(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FastApiCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFastApiCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFastApiCallContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f967(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFindOrderedHashEntryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFindOrderedHashEntryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ac54(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Float64SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloat64SameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFloat64SameValueContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatBinopOp_8d60(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloatBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFloatBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatIsOp_c3a1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloatIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFloatIsContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatUnaryOp_a019(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloatUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFloatUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameConstantOp_0401(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFrameConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFrameConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameStateOp_714a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameStateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFrameStateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceFrameStateContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericBinopOp_5d16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGenericBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceGenericBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericUnopOp_8db8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericUnopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGenericUnopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceGenericUnopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6b23(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalGetOp_067a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGlobalGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceGlobalGetContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalSetOp_0e99(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGlobalSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceGlobalSetContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsNullOp_1d05(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceIsNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceIsNullContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsRootConstantOp_24fc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsRootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceIsRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceIsRootConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_JSStackCheckOp_1cd3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const JSStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceJSStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceJSStackCheckContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c502(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadDataViewElementContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_27df(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadDictionaryFieldContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadDictionaryFieldContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ef47(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadExternalPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadExternalPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadExternalPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_63a1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadFieldByIndexContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadFieldByIndexContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadMessageOp_8ba0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadMessageContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0987(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadRootRegisterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadRootRegisterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadRootRegisterContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cfb2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadStackArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadStackArgumentContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5069(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadStackPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2776(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadTrustedPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadTrustedPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f538(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceLoadTypedElementContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_860f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMajorGCForCompilerTestingContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceMajorGCForCompilerTestingContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MakeTupleOp_c34e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MakeTupleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMakeTupleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceMakeTupleContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_288e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMaybeGrowFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceMaybeGrowFastElementsContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryBarrierOp_15e3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryBarrierOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMemoryBarrierContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceMemoryBarrierContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryCopyOp_20fc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryCopyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMemoryCopyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceMemoryCopyContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryFillOp_a190(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryFillOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMemoryFillContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceMemoryFillContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ad3f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNewArgumentsElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceNewArgumentsElementsContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewArrayOp_39bf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNewArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceNewArrayContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewConsStringOp_139d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewConsStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNewConsStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceNewConsStringContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NullOp_ReduceNullContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceNullContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_10bd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceObjectIsNumericValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceObjectIsNumericValueContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ObjectIsOp_3ca7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceObjectIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceObjectIsContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_OsrValueOp_b323(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OsrValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceOsrValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceOsrValueContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d97d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceOverflowCheckedBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceOverflowCheckedBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3bfc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceOverflowCheckedUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceOverflowCheckedUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ParameterOp_49d4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ParameterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceParameterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceParameterContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PauseOp_ReducePauseContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PauseOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePauseContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReducePauseContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PendingLoopPhiOp_c191(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PendingLoopPhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePendingLoopPhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReducePendingLoopPhiContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PhiOp_ReducePhiContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReducePhiContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PrepareForLoopOp_1cea(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PrepareForLoopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePrepareForLoopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReducePrepareForLoopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4763(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceProcessWasmArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceProcessWasmArgumentContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ProjectionOp_808a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProjectionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceProjectionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceProjectionContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RetainOp_0de7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RetainOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRetainContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceRetainContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ReturnOp_43cc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ReturnOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceReturnContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceReturnContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RootConstantOp_7490(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RootConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceRootConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RttCanonOp_f037(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RttCanonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRttCanonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceRttCanonContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RuntimeAbortOp_43f8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RuntimeAbortOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRuntimeAbortContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceRuntimeAbortContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SameValueOp_349b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSameValueContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SelectOp_1982(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSelectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSelectContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
        .base
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_15de(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4d9f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSetStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSetStackPointerContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceShiftContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128BinopOp_66ab(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128BinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_31b2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128ConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1a5b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ExtractLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128ExtractLaneContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f61a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128LaneMemoryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128LaneMemoryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e2c1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128LoadPairDeinterleaveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128LoadPairDeinterleaveContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5b8b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128LoadTransformContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1653(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128MoveLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128MoveLaneContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ReduceOp_72cc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReduceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ReduceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128ReduceContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bc84(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ReplaceLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128ReplaceLaneContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShiftOp_0b77(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128ShiftContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShuffleOp_7b95(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShuffleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ShuffleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128ShuffleContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128SplatOp_1098(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128SplatContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TernaryOp_a7e5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128TernaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TestOp_609f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TestOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128TestContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128TestContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128UnaryOp_a294(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd128UnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256BinopOp_0780(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256BinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3d50(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256ConstantContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7bc1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256Extract128LaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256Extract128LaneContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9b32(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256LoadTransformContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShiftOp_1953(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256ShiftContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufdOp_e84f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufdOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ShufdContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256ShufdContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufpsOp_9660(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufpsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ShufpsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256ShufpsContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256SplatOp_b768(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256SplatContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256TernaryOp_4a59(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256TernaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnaryOp_e394(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256UnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnpackOp_0bb8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnpackOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256UnpackContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimd256UnpackContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0a3a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SimdPack128To256Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimdPack128To256Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSimdPack128To256Continuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fab3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStackPointerGreaterThanContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStackPointerGreaterThanContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StackSlotOp_f936(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackSlotOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStackSlotContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStackSlotContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StaticAssertOp_03a6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StaticAssertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStaticAssertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStaticAssertContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7244(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStoreDataViewElementContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreMessageOp_ee47(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStoreMessageContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStoreContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_056e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStoreTypedElementContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAsWtf16Op_2440(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringAsWtf16Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringAsWtf16Continuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAtOp_0e72(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringAtContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3889(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringComparisonContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringConcatOp_e8dd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringConcatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringConcatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringConcatContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6fb4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringFromCodePointAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringFromCodePointAtContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringIndexOfOp_ee8f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringIndexOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringIndexOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringIndexOfContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringLengthOp_3c89(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c251(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringLocaleCompareIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringLocaleCompareIntlContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fd6b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringOrOddballStrictEqualContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringOrOddballStrictEqualContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a475(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringPrepareForGetCodeUnitContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringPrepareForGetCodeUnitContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringSliceOp_66ee(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSliceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringSliceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringSliceContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f146(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSubstringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringSubstringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringSubstringContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e0b4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringToCaseIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStringToCaseIntlContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bf77(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStructAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStructAtomicRMWContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructGetOp_f5d6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStructGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStructGetContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructSetOp_bec5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStructSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceStructSetContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SwitchOp_0180(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SwitchOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSwitchContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceSwitchContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TaggedBitcastOp_e62c(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TaggedBitcastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTaggedBitcastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTaggedBitcastContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TailCallOp_9b65(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TailCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTailCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTailCallContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_34f1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceToNumberOrNumericContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceToNumberOrNumericContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8de9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTransitionAndStoreArrayElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTransitionAndStoreArrayElementContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_db85(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTransitionElementsKindContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTransitionElementsKindContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_56b7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTransitionElementsKindOrCheckMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTransitionElementsKindOrCheckMapContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TrapIfOp_9880(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TrapIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTrapIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTrapIfContinuation::new(this as *mut StackCheckLoweringReducer_7a47),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bfe4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c446(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TryChangeOp_a66b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TryChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTryChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTryChangeContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dc78(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TypedArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTypedArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceTypedArrayLengthContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_UnreachableOp_299b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const UnreachableOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceUnreachableContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceUnreachableContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_719d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmAllocateArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmAllocateArrayContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0629(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateStructOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmAllocateStructContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmAllocateStructContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d77b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmFXArgBufferContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmFXArgBufferContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_01a8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmIncCoverageCounterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmIncCoverageCounterContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmRefFuncOp_70b1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmRefFuncOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmRefFuncContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmRefFuncContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmStackCheckOp_d730(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmStackCheckContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTrapOp_dbe9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTrapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTrapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmTrapContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5562(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTypeAnnotationContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmTypeAnnotationContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCastOp_5000(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTypeCastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmTypeCastContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCheckOp_1baa(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTypeCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWasmTypeCheckContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c850(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WeakCollectionGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWeakCollectionGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWeakCollectionGetContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3a94(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word32PairBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord32PairBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWord32PairBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64Add3Op_0519(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64Add3Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord64Add3Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWord64Add3Continuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8b18(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord64AddSub128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWord64AddSub128BinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64MulWideOp_af4d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64MulWideOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord64MulWideContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWord64MulWideContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_39fd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWordBinopDeoptOnOverflowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWordBinopDeoptOnOverflowContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordBinopOp_b6e0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWordBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWordBinopContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordUnaryOp_cf46(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable_Liveness::op_index(
            optional_FixedOpIndexSidetable_Liveness::op_deref(&raw mut (*this).liveness_),
            ig_index,
        ) == OperationState::kDead
        {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWordUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_15e1_ReduceWordUnaryContinuation::new(
                this as *mut StackCheckLoweringReducer_7a47,
            ),
            ig_index,
            op,
        )
    }
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn IsLeafFunction(this: *const Self) -> bool {
        DeadCodeAnalysis::is_leaf_function(&raw const (*this).analyzer_)
    }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn IsLeafFunction(this: *const Self) -> bool {
        DeadCodeAnalysis::is_leaf_function(&raw const (*this).analyzer_)
    }
}

impl DeadCodeEliminationReducer_0696 {
    #[inline]
    pub unsafe fn TryRewriteBranch(this: *mut Self, index: OpIndex) -> bool {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable_BlockIndex::contains(
            &raw const (*this).branch_rewrite_targets_,
            index,
            &raw mut goto_target,
        ) {
            AssemblerOpInterface_13d8::Goto(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_0735
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                GraphVisitor_0735::MapToNewGraph(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_0735,
                    Graph::Get_BlockIndex_const(
                        Assembler_GraphVisitor_81c9::input_graph(Self::Asm(this)),
                        *goto_target,
                    ),
                ),
            );
            return true;
        }
        false
    }
}

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn TryRewriteBranch(this: *mut Self, index: OpIndex) -> bool {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable_BlockIndex::contains(
            &raw const (*this).branch_rewrite_targets_,
            index,
            &raw mut goto_target,
        ) {
            AssemblerOpInterface_7df2::Goto(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_d752
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base
                    .base,
                GraphVisitor_d752::MapToNewGraph(
                    &raw const (*Self::Asm(this)).base_GraphVisitor_d752,
                    Graph::Get_BlockIndex_const(
                        Assembler_GraphVisitor_46d9::input_graph(Self::Asm(this)),
                        *goto_target,
                    ),
                ),
            );
            return true;
        }
        false
    }
}
