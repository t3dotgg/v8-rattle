// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_FixedOpIndexSidetable_Liveness_0};
use crate::lib::__utility::pair::pair_ddc6;
use crate::lib::tuple::tuple_98a2;
use crate::src::base::iterator::iterator_range;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::SmallVector_Block_ptr_4;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface, Assembler_GraphVisitor_46d9, Assembler_GraphVisitor_81c9, GraphEmitter_002e,
    GraphEmitter_2ebf, ReducerBase,
};
use crate::src::compiler::turboshaft::copying_phase::{GraphVisitor, GraphVisitor_0735};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::{
    DuplicationOptimizationReducer_4b8e, DuplicationOptimizationReducer_926a,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph, Graph_OpIndexIterator};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer_5e3e;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, V};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer_48ed;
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
    ObjectIsNumericValueOp, ObjectIsOp, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp,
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
    FixedBlockSidetable, FixedOpIndexSidetable, FixedSidetable, SparseOpIndexSideTable,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, UniformReducerAdapter_15e1, UniformReducerAdapter_15e1_ReduceAbortCSADcheckContinuation,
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
    UniformReducerAdapter_15e1_ReduceWordUnaryContinuation,
    turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf,
    turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b,
    turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_94b0d,
    turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95,
    turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_adfb1,
    turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_84bb9,
    turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_9fd1f,
    turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_d0399,
    turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_40bb1,
    turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_e91df,
    turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db,
    turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1,
    turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5,
    turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f,
    turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29,
    turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed,
    turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3,
    turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033,
    turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35,
    turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27,
    turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f,
    turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_515a7,
    turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3,
    turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_795af,
    turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3,
    turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b,
    turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd,
    turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f,
    turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13,
    turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647,
    turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3,
    turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9,
    turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35,
    turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9,
    turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7,
    turboshaft_UniformReducerAdapter_ReduceDeadContinuation_0b941,
    turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf,
    turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_2937d,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79,
    turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_d6273,
    turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479,
    turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f,
    turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_5113f,
    turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79,
    turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517,
    turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd,
    turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41,
    turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b,
    turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5,
    turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab,
    turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5,
    turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_c19ef,
    turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_26f99,
    turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f,
    turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_d5d41,
    turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_9b12f,
    turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_e08ad,
    turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_77917,
    turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9,
    turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf,
    turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03,
    turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35,
    turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b,
    turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d,
    turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b,
    turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd,
    turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343,
    turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57,
    turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b,
    turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01,
    turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff,
    turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427,
    turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf,
    turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7,
    turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_82259,
    turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_16d5b,
    turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3,
    turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b,
    turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01,
    turboshaft_UniformReducerAdapter_ReduceNullContinuation_e629f,
    turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7,
    turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d,
    turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db,
    turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809,
    turboshaft_UniformReducerAdapter_ReducePauseContinuation_33869,
    turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251,
    turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059,
    turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301,
    turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_1a469,
    turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27,
    turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573,
    turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61,
    turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_49705,
    turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7,
    turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185,
    turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5,
    turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79,
    turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b,
    turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3,
    turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627,
    turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b,
    turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_83f1d,
    turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7,
    turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_bbc5f,
    turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_5f475,
    turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_c213f,
    turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_3c499,
    turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_44f73,
    turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb,
    turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5,
    turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_488ef,
    turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb,
    turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d,
    turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313,
    turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23,
    turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_6bb95,
    turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_c91e3,
    turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4bf23,
    turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_3f4d7,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_66467,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_2e769,
    turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_d5995,
    turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_7e383,
    turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_91263,
    turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_07563,
    turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_8a04d,
    turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_946b5,
    turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63,
    turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419,
    turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7,
    turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9,
    turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3,
    turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907,
    turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735,
    turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_2e383,
    turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d,
    turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39,
    turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f,
    turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261,
    turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5,
    turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9,
    turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631,
    turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347,
    turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_b4bf1,
    turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_2666d,
    turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99,
    turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d,
    turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_d8659,
    turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_84a37,
    turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_19273,
    turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33,
    turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561,
    turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d,
    turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_c4d65,
    turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb,
    turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647,
    turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b,
    turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61,
    turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79,
    turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_ac231,
    turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_7942f,
    turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_cb8b3,
    turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_2af8d,
    turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_bd371,
    turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_4153d,
    turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_121e9,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_2a3c1,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_7ab19,
    turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_04943,
    turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f,
    turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b,
    turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_343cf,
    turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_285d3,
    turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_3ac9d,
    turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761,
    turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05,
    turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{ValueNumberingReducer_584f, ValueNumberingReducer_5f26};
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer_a4ab;
use crate::src::copies::lib::tuple::tie_a287;
use crate::src::zone::zone::Zone;

// General overview
//
// DeadCodeAnalysis iterates the graph backwards to propagate liveness
// information. This information consists of the ControlState and the
// OperationState.
//
// OperationState reflects the liveness of operations. An operation is live if
//
//   1) The operation has the `IsRequiredWhenUnused()` property.
//   2) Any of its outputs is live (is used in a live operation).
//
// If the operation is not live, it is dead and can be eliminated.
//
// ControlState describes to which block we could jump immediately without
// changing the program semantics. That is missing any side effects, required
// control flow or any live operations. This information is then used
// at BranchOps to rewrite them to a GotoOp towards the corresponding block.
// From the output control state(s) c after an operation, the control state c'
// before the operation is computed as follows:
//
//                           | Bi               if ct, cf are Bi or Unreachable
//   c' = [Branch](ct, cf) = {
//                           | NotEliminatable  otherwise
//
// And if c' = Bi, then the BranchOp can be rewritten into GotoOp(Bi).
//
//                           | NotEliminatable  if Op is live
//            c' = [Op](c) = {
//                           | c                otherwise
//
//                           | Bk               if c = Bk
//       c' = [Merge i](c) = { Bi               if Merge i has no live phis
//                           | NotEliminatable  otherwise
//
// Where Merge is an imaginary operation at the start of every merge block. This
// is the important part for the analysis. If block `Merge i` does not have any
// live phi operations, then we don't necessarily need to distinguish the
// control flow paths going into that block and if we further don't encounter
// any live operations along any of the paths leading to `Merge i`
// starting at some BranchOp, we can skip both branches and eliminate the
// control flow entirely by rewriting the BranchOp into a GotoOp(Bi). Notice
// that if the control state already describes a potential Goto-target Bk, then
// we do not replace that in order to track the farthest block we can jump to.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ControlState {
    pub kind: ControlState_Kind,
    pub block: BlockIndex,
}

/// Lattice:
///
///  NotEliminatable
///     /  |  \
///    B1 ... Bn
///     \  |  /
///    Unreachable
///
/// We use ControlState to propagate information during the analysis about how
/// branches can be rewritten. Read the values like this:
/// - NotEliminatable: We cannot rewrite a branch, because we need the control
/// flow (e.g. because we have seen live operations on either branch or need
/// the phi at the merge).
/// - Bj: Control can be rewritten to go directly to Block Bj, because all
/// paths to that block are free of live operations.
/// - Unreachable: This is the bottom element and it represents that we haven't
/// seen anything live yet and are free to rewrite branches to any block
/// reachable from the current block.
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
                if (*rhs).kind == Self::kUnreachable {
                    return lhs;
                }
                if (*rhs).kind == Self::kNotEliminatable {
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
    if lhs.kind != rhs.kind {
        return false;
    }
    if lhs.kind == ControlState::kBlock {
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

/// Lattice:
///
///   Live
///    |
///   Dead
///
/// Describes the liveness state of an operation.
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
    pub liveness_: FixedOpIndexSidetable<u8>,
    pub entry_control_state_: FixedBlockSidetable<ControlState>,
    pub rewritable_branch_targets_: SparseOpIndexSideTable<BlockIndex>,
    /// The stack check at function entry of leaf functions can be eliminated, as
    /// it is guaranteed that another stack check will be hit eventually. This flag
    /// records if the current function is a leaf function.
    pub is_leaf_function_: bool,
}

impl DeadCodeAnalysis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_dtor_8d9b7(&raw mut (*this).rewritable_branch_targets_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph: *mut Graph, phase_zone: *mut Zone) {
        (*this).graph_ = graph;
        (*this).liveness_ = FixedOpIndexSidetable::<u8>::new_T(
            Graph::op_id_count(graph) as usize,
            OperationState::kDead,
            phase_zone,
            graph,
        );
        (*this).entry_control_state_ = FixedBlockSidetable::<ControlState>::new_T(
            Graph::block_count(graph) as usize,
            ControlState::Unreachable(),
            phase_zone,
        );
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_ctor_Zone_ptr_Graph_ptr_26066(
            &raw mut (*this).rewritable_branch_targets_,
            phase_zone,
            graph,
        );
        (*this).is_leaf_function_ = true;
    }

    #[inline]
    pub unsafe fn Run_0(ret: *mut pair_ddc6, this: *mut Self) {
        let mut unprocessed_count = Graph::block_count((*this).graph_);
        while unprocessed_count > 0 {
            let block_index = BlockIndex::new_u32(unprocessed_count.wrapping_sub(1));
            unprocessed_count = unprocessed_count.wrapping_sub(1);
            let block = Graph::Get_BlockIndex((*this).graph_, block_index) as *const Block;
            Self::ProcessBlock_0(this, block, &raw mut unprocessed_count);
        }
        pair_ddc6::ctor_efe6(ret, &raw mut (*this).liveness_, &raw mut (*this).rewritable_branch_targets_);
    }

    #[inline]
    pub unsafe fn ProcessBlock_0(this: *mut Self, block: *const Block, unprocessed_count: *mut u32) {
        rt::local!(successors, SmallVector_Block_ptr_4);
        SuccessorBlocks(successors, Block::turboshaft_LastOperation_Graph_ref_const_70277(block, (*this).graph_));
        let _successors = rt::guard(successors);
        let mut control_state = ControlState::Unreachable();
        let mut i: usize = 0;
        while i < SmallVector_Block_ptr_4::size(successors) {
            let r = FixedSidetable::<ControlState, BlockIndex>::op_index_BlockIndex(
                &raw mut (*this).entry_control_state_.base,
                Block::index(*SmallVector_Block_ptr_4::op_index(successors, i)),
            ) as *const ControlState;
            control_state = ControlState::LeastUpperBound(control_state, r);
            i = i.wrapping_add(1);
        }
        // If control_state == ControlState::Block(b), then the merge block b is
        // reachable through every path starting at the current block without any
        // live operations.

        let op_range = Graph::OperationIndices((*this).graph_, block);
        let mut has_live_phis = false;
        let mut it = iterator_range::<Graph_OpIndexIterator>::base_end_const_5cd47(&raw const op_range);
        while it.op_ne(iterator_range::<Graph_OpIndexIterator>::base_begin_const_1eae7(&raw const op_range)) {
            Graph_OpIndexIterator::op_dec(&raw mut it);
            let index = it.op_deref();
            let op = Graph::Get((*this).graph_, index) as *const Operation;
            let mut op_state = *FixedOpIndexSidetable::<u8>::op_index(&raw mut (*this).liveness_, index);
            if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<DeadOp>::turboshaft_opcode_72616 }>(op) {
                // Operation is already recognized as dead by a previous analysis.
            } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<CallOp>::turboshaft_opcode_d52f4 }>(op)
            {
                // The function contains a call, so it's not a leaf function.
                (*this).is_leaf_function_ = false;
            } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<BranchOp>::turboshaft_opcode_5cf51 }>(
                op,
            ) || Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<GotoOp>::turboshaft_opcode_ae64e }>(
                op,
            ) {
                if op_ne(control_state, ControlState::NotEliminatable()) {
                    // Branch is still dead.
                    // If we know a target block we can rewrite into a goto.
                    if control_state.kind == ControlState::kBlock {
                        let target = control_state.block;
                        *SparseOpIndexSideTable::<BlockIndex>::turboshaft_op_index_OpIndex_9b91a(
                            &raw mut (*this).rewritable_branch_targets_,
                            index,
                        ) = target;
                    }
                } else {
                    // Branch is live. We cannot rewrite it.
                    op_state = OperationState::kLive;
                    SparseOpIndexSideTable::<BlockIndex>::remove(&raw mut (*this).rewritable_branch_targets_, index);
                }
            } else if Operation::IsRequiredWhenUnused(op) {
                op_state = OperationState::kLive;
            } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(op)
            {
                has_live_phis = has_live_phis || op_state == OperationState::kLive;
                if Block::IsLoop(block) {
                    let phi = Operation::Cast_const::<PhiOp>(op);
                    // Check if the operation state of the input coming from the backedge
                    // changes the liveness of the phi. In that case, trigger a revisit of
                    // the loop.
                    if *FixedOpIndexSidetable::<u8>::op_index(
                        &raw mut (*this).liveness_,
                        *OperationT::<PhiOp>::turboshaft_inputs_const_1f6ad(phi as *const OperationT<PhiOp>)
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
            // TODO(nicohartmann@): Handle Stack Guards to allow elimination of
            // otherwise empty loops.
            //
            // if(const CallOp* call = op.TryCast<CallOp>()) {
            //   if(std::string(call->descriptor->descriptor->debug_name())
            //     == "StackGuard") {
            //       DCHECK_EQ(op_state, OperationState::kLive);
            //       op_state = OperationState::kWeakLive;
            //     }
            // }

            // If everything is still dead. We don't need to update anything.
            if op_state == OperationState::kDead {
                continue;
            }
            // We have a live operation.
            *FixedOpIndexSidetable::<u8>::op_index(&raw mut (*this).liveness_, index) = op_state;
            let range_1 = Operation::inputs(op);
            for input in rt::values(range_1.begin(), range_1.end()) {
                let old_input_state = *FixedOpIndexSidetable::<u8>::op_index(&raw mut (*this).liveness_, input);
                let new_input_state = OperationState::LeastUpperBound(old_input_state, op_state);
                *FixedOpIndexSidetable::<u8>::op_index(&raw mut (*this).liveness_, input) = new_input_state;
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
                if control_state.kind != ControlState::kBlock {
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
                *FixedSidetable::<ControlState, BlockIndex>::op_index_BlockIndex(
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
        *FixedSidetable::<ControlState, BlockIndex>::op_index_BlockIndex(
            &raw mut (*this).entry_control_state_.base,
            Block::index(block),
        ) = control_state;
    }

    #[inline]
    pub unsafe fn is_leaf_function(this: *const Self) -> bool { (*this).is_leaf_function_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationReducer<Next> {
    pub base: UniformReducerAdapter<Next>,
    pub liveness_:
        __Cr_optional_695cf<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>,
    pub branch_rewrite_targets_: SparseOpIndexSideTable<BlockIndex>,
    pub analyzer_: DeadCodeAnalysis,
}

impl DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>> {
    #[inline]
    pub unsafe fn turboshaft_ctor_5c224(this: *mut Self) {
        UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::turboshaft_ctor_bd6d7(
            this as *mut UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
        );
        (*this).liveness_ = __Cr_optional_695cf::<
            FixedOpIndexSidetable<u8>,
            __optional_move_base_FixedOpIndexSidetable_Liveness_0,
        >::__Cr_new_5e35f();
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_ctor_Zone_ptr_Graph_ptr_26066(
            &raw mut (*this).branch_rewrite_targets_,
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
            Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
        );
        DeadCodeAnalysis::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_81c9::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
            Assembler_GraphVisitor_81c9::phase_zone(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_06da5(this: *mut Self) {
        DeadCodeAnalysis::dtor(&raw mut (*this).analyzer_);
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_dtor_8d9b7(&raw mut (*this).branch_rewrite_targets_);
        __Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_dtor_c5995(&raw mut (*this).liveness_);
        UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>::turboshaft_dtor_1dbbd(
            this as *mut UniformReducerAdapter<StackCheckLoweringReducer<GrowableStacksReducer_5e3e>>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_66bae(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        if Self::turboshaft_TryRewriteBranch_OpIndex_6f054(this, ig_index.base) {
            return V::<None_>::Invalid();
        }
        DuplicationOptimizationReducer_926a::turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_276cc(
            this as *mut DuplicationOptimizationReducer_926a,
            ig_index,
            branch,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphGoto_V_None__GotoOp_ref_6b165(
        this: *mut Self,
        ig_index: V<None_>,
        gto: *const GotoOp,
    ) -> V<None_> {
        if Self::turboshaft_TryRewriteBranch_OpIndex_6f054(this, ig_index.base) {
            return V::<None_>::new();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_584f>::turboshaft_ReduceInputGraphGoto_OpIndex_GotoOp_ref_47a8e(this as *mut UniformReducerAdapter<ValueNumberingReducer_584f>, ig_index.base, gto))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_e2c1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AbortCSADcheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_AbortCSADcheckOp_ref_a3df8(
            &mut turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_AllocateOp_ref_7c77b(
            &mut turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_94b0d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_AnyConvertExternOp_ref_09f2d(
            &mut turboshaft_UniformReducerAdapter_ReduceAnyConvertExternContinuation_94b0d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArgumentsLengthOp_ref_fd09a(
            &mut turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_adfb1::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArrayAtomicRMWOp_ref_1dc22(
            &mut turboshaft_UniformReducerAdapter_ReduceArrayAtomicRMWContinuation_adfb1::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_84bb9::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArrayGetOp_ref_aecdb(
            &mut turboshaft_UniformReducerAdapter_ReduceArrayGetContinuation_84bb9::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_9fd1f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArrayLengthOp_ref_608df(
            &mut turboshaft_UniformReducerAdapter_ReduceArrayLengthContinuation_9fd1f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_d0399::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ArraySetOp_ref_4e73c(
            &mut turboshaft_UniformReducerAdapter_ReduceArraySetContinuation_d0399::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_40bb1::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_AssertNotNullOp_ref_d54e2(
            &mut turboshaft_UniformReducerAdapter_ReduceAssertNotNullContinuation_40bb1::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_e91df::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_AssumeMapOp_ref_12543(
            &mut turboshaft_UniformReducerAdapter_ReduceAssumeMapContinuation_e91df::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_AtomicRMWOp_ref_2b724(
            &mut turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_AtomicWord32PairOp_ref_39f8c(
            &mut turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_BigIntBinopOp_ref_2630d(
            &mut turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_BigIntComparisonOp_ref_fc302(
            &mut turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_BigIntUnaryOp_ref_4d674(
            &mut turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_BitcastWord32PairToFloat64Op_ref_0f372(
            &mut turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_CallOp_ReduceCallContinuation_OpIndex_CallOp_ref_454_4ddad(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CallOp_ref_97359(
            &mut turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CatchBlockBeginOp_ref_fd43b(
            &mut turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ChangeOp_ref_21d78(
            &mut turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ChangeOrDeoptOp_ref_568ad(
            &mut turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckEqualsInternalizedStringOp_ref_a6397(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_515a7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckExceptionOp_ref_ebc23(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckExceptionContinuation_515a7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckHomomorphicOp_ref_2f644(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_795af::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckMaglevTypeOp_ref_362f7(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckMaglevTypeContinuation_795af::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckMapsOp_ref_f1de2(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckTurboshaftTypeOfOp_ref_f66df(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CheckedClosureOp_ref_a114e(
            &mut turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CommentOp_ref_cd189(
            &mut turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_CompareMapsOp_ref_24d63(
            &mut turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ComparisonOp_ref_37b75(
            &mut turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConstantOp_ref_fd231(
            &mut turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToObjectOp_ref_81ab9(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOp_ref_1bcea(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOrDeoptOp_r_5437f(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertOp_ref_63309(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertUntaggedToJSPrimitiveOp_ref_c4c43(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ConvertWordToSmiOrDeoptOp_ref_011e0(
            &mut turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation_OpIndex_DeadOp_ref_454_55a29(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDeadContinuation_0b941::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_DeadOp_ref_abd6e(
            &mut turboshaft_UniformReducerAdapter_ReduceDeadContinuation_0b941::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_DebugBreakOp_ref_86d91(
            &mut turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_2937d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_DebugPrintOp_ref_9677e(
            &mut turboshaft_UniformReducerAdapter_ReduceDebugPrintContinuation_2937d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeIfOp_ref_bff87(
            &mut turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeOp_ref_465c2(
            &mut turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_d6273::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_DidntThrowOp_ref_47c8b(
            &mut turboshaft_UniformReducerAdapter_ReduceDidntThrowContinuation_d6273::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_DoubleArrayMinMaxOp_ref_4205b(
            &mut turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_EnsureWritableFastElementsOp_ref_cafd7(
            &mut turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_5113f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ExternConvertAnyOp_ref_46401(
            &mut turboshaft_UniformReducerAdapter_ReduceExternConvertAnyContinuation_5113f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_FastApiCallOp_ref_c5986(
            &mut turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_FindOrderedHashEntryOp_ref_a2e33(
            &mut turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Float64SameValueOp_ref_c6dba(
            &mut turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_FloatBinopOp_ref_cc379(
            &mut turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_FloatIsOp_ref_7d8fc(
            &mut turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_FloatUnaryOp_ref_9ba01(
            &mut turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_FrameConstantOp_ref_72cb0(
            &mut turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_FrameStateOp_ref_1ba22(
            &mut turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_c19ef::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_GenericBinopOp_ref_0c48f(
            &mut turboshaft_UniformReducerAdapter_ReduceGenericBinopContinuation_c19ef::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_26f99::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_GenericUnopOp_ref_0c515(
            &mut turboshaft_UniformReducerAdapter_ReduceGenericUnopContinuation_26f99::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_GetContinuationPreservedEmbedderDataOp__7ba71(
            &mut turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_d5d41::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_GlobalGetOp_ref_b35b1(
            &mut turboshaft_UniformReducerAdapter_ReduceGlobalGetContinuation_d5d41::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_9b12f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_GlobalSetOp_ref_a4cb7(
            &mut turboshaft_UniformReducerAdapter_ReduceGlobalSetContinuation_9b12f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_e08ad::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_IsNullOp_ref_1faa6(
            &mut turboshaft_UniformReducerAdapter_ReduceIsNullContinuation_e08ad::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_77917::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_IsRootConstantOp_ref_a511f(
            &mut turboshaft_UniformReducerAdapter_ReduceIsRootConstantContinuation_77917::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_JSStackCheckOp_ref_37138(
            &mut turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadDataViewElementOp_ref_3968b(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadDictionaryFieldOp_ref_d92de(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadExternalPointerOp_ref_3ebcc(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadFieldByIndexOp_ref_91bfc(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadMessageOp_ref_1ec6e(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation_OpIndex_LoadOp_ref_454_4a0bf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadOp_ref_8f923(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadRootRegisterOp_ref_7a0af(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadStackArgumentOp_ref_5a99a(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadStackPointerOp_ref_0590f(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadTrustedPointerOp_ref_ea316(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_LoadTypedElementOp_ref_ccaec(
            &mut turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_MajorGCForCompilerTestingOp_ref_345be(
            &mut turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_MakeTupleOp_ref_89de7(
            &mut turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_MaybeGrowFastElementsOp_ref_b1ca9(
            &mut turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_MemoryBarrierOp_ref_96feb(
            &mut turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_82259::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_MemoryCopyOp_ref_55e06(
            &mut turboshaft_UniformReducerAdapter_ReduceMemoryCopyContinuation_82259::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_16d5b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_MemoryFillOp_ref_a640b(
            &mut turboshaft_UniformReducerAdapter_ReduceMemoryFillContinuation_16d5b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_NewArgumentsElementsOp_ref_e4ebb(
            &mut turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_NewArrayOp_ref_877e5(
            &mut turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_NewConsStringOp_ref_d915d(
            &mut turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_NullOp_ReduceNullContinuation_OpIndex_NullOp_ref_454_7ad4f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceNullContinuation_e629f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_NullOp_ref_34f1f(
            &mut turboshaft_UniformReducerAdapter_ReduceNullContinuation_e629f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ObjectIsNumericValueOp_ref_cf7ce(
            &mut turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ObjectIsOp_ref_c59e0(
            &mut turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_OsrValueOp_ref_2b110(
            &mut turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedBinopOp_ref_87045(
            &mut turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedUnaryOp_ref_6144e(
            &mut turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ParameterOp_ref_368c7(
            &mut turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_PauseOp_ReducePauseContinuation_OpIndex_PauseOp_ref_454_37187(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PauseOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePauseContinuation_33869::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_PauseOp_ref_b2477(
            &mut turboshaft_UniformReducerAdapter_ReducePauseContinuation_33869::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_PendingLoopPhiOp_ref_d6d72(
            &mut turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_PhiOp_ReducePhiContinuation_OpIndex_PhiOp_ref_454_f6bdd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_PhiOp_ref_b3be2(
            &mut turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_PrepareForLoopOp_ref_ba308(
            &mut turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_1a469::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ProcessWasmArgumentOp_ref_8668e(
            &mut turboshaft_UniformReducerAdapter_ReduceProcessWasmArgumentContinuation_1a469::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ProjectionOp_ref_be073(
            &mut turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_RetainOp_ref_ddbbd(
            &mut turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ReturnOp_ref_02aa9(
            &mut turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_49705::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_RootConstantOp_ref_fbc42(
            &mut turboshaft_UniformReducerAdapter_ReduceRootConstantContinuation_49705::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_RttCanonOp_ref_dff36(
            &mut turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_RuntimeAbortOp_ref_6c591(
            &mut turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_SameValueOp_ref_42118(
            &mut turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_SelectOp_ref_46276(
            &mut turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_SetContinuationPreservedEmbedderDataOp__82d50(
            &mut turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_SetStackPointerOp_ref_71137(
            &mut turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation_OpIndex_ShiftOp_ref_454_fcab7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ShiftOp_ref_46289(
            &mut turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128BinopOp_ref_ecec2(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_83f1d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ConstantOp_ref_67a84(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ConstantContinuation_83f1d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ExtractLaneOp_ref_d6d34(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_bbc5f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128LaneMemoryOp_ref_60fa3(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128LaneMemoryContinuation_bbc5f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_5f475::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadPairDeinterleaveOp_ref_859a6(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128LoadPairDeinterleaveContinuation_5f475::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_c213f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadTransformOp_ref_29460(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128LoadTransformContinuation_c213f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_3c499::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128MoveLaneOp_ref_2f1d0(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128MoveLaneContinuation_3c499::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_44f73::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ReduceOp_ref_f5c92(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ReduceContinuation_44f73::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ReplaceLaneOp_ref_3549b(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ShiftOp_ref_feae6(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_488ef::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128ShuffleOp_ref_c015a(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128ShuffleContinuation_488ef::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128SplatOp_ref_1be82(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128TernaryOp_ref_9c23b(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128TestOp_ref_2225c(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd128UnaryOp_ref_c5fdb(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_6bb95::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256BinopOp_ref_1e2fb(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256BinopContinuation_6bb95::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_c91e3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ConstantOp_ref_110af(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ConstantContinuation_c91e3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4bf23::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256Extract128LaneOp_ref_bff55(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256Extract128LaneContinuation_4bf23::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_3f4d7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256LoadTransformOp_ref_ba642(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256LoadTransformContinuation_3f4d7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_66467::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ShiftOp_ref_91849(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ShiftContinuation_66467::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_2e769::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufdOp_ref_cf4f2(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ShufdContinuation_2e769::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_d5995::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufpsOp_ref_9f066(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256ShufpsContinuation_d5995::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_7e383::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256SplatOp_ref_40e3c(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256SplatContinuation_7e383::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_91263::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256TernaryOp_ref_b5f6e(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256TernaryContinuation_91263::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_07563::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256UnaryOp_ref_14944(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256UnaryContinuation_07563::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_8a04d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Simd256UnpackOp_ref_4ea69(
            &mut turboshaft_UniformReducerAdapter_ReduceSimd256UnpackContinuation_8a04d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_946b5::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_SimdPack128To256Op_ref_55e19(
            &mut turboshaft_UniformReducerAdapter_ReduceSimdPack128To256Continuation_946b5::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StackPointerGreaterThanOp_ref_2983d(
            &mut turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StackSlotOp_ref_4763a(
            &mut turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StaticAssertOp_ref_3fb76(
            &mut turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StoreDataViewElementOp_ref_ab693(
            &mut turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StoreMessageOp_ref_bfbb9(
            &mut turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation_OpIndex_StoreOp_ref_454_abcb0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StoreOp_ref_08c90(
            &mut turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StoreTypedElementOp_ref_2b2ed(
            &mut turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_2e383::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringAsWtf16Op_ref_3586d(
            &mut turboshaft_UniformReducerAdapter_ReduceStringAsWtf16Continuation_2e383::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringAtOp_ref_fb0b4(
            &mut turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringComparisonOp_ref_fd5c7(
            &mut turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringConcatOp_ref_8446c(
            &mut turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringFromCodePointAtOp_ref_f0b25(
            &mut turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringIndexOfOp_ref_4b182(
            &mut turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringLengthOp_ref_31755(
            &mut turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringLocaleCompareIntlOp_ref_733c8(
            &mut turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringOrOddballStrictEqualOp_ref_cab57(
            &mut turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_b4bf1::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringPrepareForGetCodeUnitOp_ref_e85ce(
            &mut turboshaft_UniformReducerAdapter_ReduceStringPrepareForGetCodeUnitContinuation_b4bf1::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_2666d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringSliceOp_ref_29fde(
            &mut turboshaft_UniformReducerAdapter_ReduceStringSliceContinuation_2666d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringSubstringOp_ref_80466(
            &mut turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StringToCaseIntlOp_ref_957eb(
            &mut turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_d8659::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StructAtomicRMWOp_ref_81efc(
            &mut turboshaft_UniformReducerAdapter_ReduceStructAtomicRMWContinuation_d8659::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_84a37::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StructGetOp_ref_a91a8(
            &mut turboshaft_UniformReducerAdapter_ReduceStructGetContinuation_84a37::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_19273::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_StructSetOp_ref_2fb71(
            &mut turboshaft_UniformReducerAdapter_ReduceStructSetContinuation_19273::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_SwitchOp_ref_48d31(
            &mut turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TaggedBitcastOp_ref_82589(
            &mut turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TailCallOp_ref_7383a(
            &mut turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_c4d65::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_ToNumberOrNumericOp_ref_50d7b(
            &mut turboshaft_UniformReducerAdapter_ReduceToNumberOrNumericContinuation_c4d65::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionAndStoreArrayElementOp_ref_58d0d(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOp_ref_ef752(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOrCheckMapOp_ref_80bff(
            &mut turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TrapIfOp_ref_d78c8(
            &mut turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToUntaggedOp_ref_cfba3(
            &mut turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToWord32OrDeoptOp_re_a69d0(
            &mut turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TryChangeOp_ref_914d3(
            &mut turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_TypedArrayLengthOp_ref_2ea02(
            &mut turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_UnreachableOp_ref_71677(
            &mut turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_ac231::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateArrayOp_ref_c4ab0(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmAllocateArrayContinuation_ac231::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_7942f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateStructOp_ref_fb126(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmAllocateStructContinuation_7942f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_cb8b3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmFXArgBufferOp_ref_9cb5d(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmFXArgBufferContinuation_cb8b3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_2af8d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmIncCoverageCounterOp_ref_4ba3a(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmIncCoverageCounterContinuation_2af8d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_bd371::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmRefFuncOp_ref_6c636(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmRefFuncContinuation_bd371::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_4153d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmStackCheckOp_ref_2d4e0(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmStackCheckContinuation_4153d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_121e9::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTrapOp_ref_0f3a1(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTrapContinuation_121e9::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_2a3c1::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTypeAnnotationOp_ref_cbc58(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTypeAnnotationContinuation_2a3c1::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_7ab19::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCastOp_ref_def8b(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTypeCastContinuation_7ab19::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_04943::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCheckOp_ref_9e0e0(
            &mut turboshaft_UniformReducerAdapter_ReduceWasmTypeCheckContinuation_04943::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WeakCollectionGetOp_ref_4212c(
            &mut turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word32PairBinopOp_ref_5595b(
            &mut turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_343cf::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word64Add3Op_ref_c3207(
            &mut turboshaft_UniformReducerAdapter_ReduceWord64Add3Continuation_343cf::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_285d3::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word64AddSub128BinopOp_ref_a1072(
            &mut turboshaft_UniformReducerAdapter_ReduceWord64AddSub128BinopContinuation_285d3::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_3ac9d::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_Word64MulWideOp_ref_7ccf3(
            &mut turboshaft_UniformReducerAdapter_ReduceWord64MulWideContinuation_3ac9d::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WordBinopDeoptOnOverflowOp_ref_42667(
            &mut turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WordBinopOp_ref_02a36(
            &mut turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7::<
            StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
        >::turboshaft_ReduceInputGraph_OpIndex_WordUnaryOp_ref_b8312(
            &mut turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7::<
                StackCheckLoweringReducer<GrowableStacksReducer_5e3e>,
            >::new(this as *mut StackCheckLoweringReducer<GrowableStacksReducer_5e3e>),
            ig_index,
            op,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_TryRewriteBranch_OpIndex_6f054(this: *mut Self, index: OpIndex) -> bool {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable::<BlockIndex>::contains(
            &raw const (*this).branch_rewrite_targets_,
            index,
            &raw mut goto_target,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_002e>>::turboshaft_Goto_Block_ptr_de7ae(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_81c9>(this))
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
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_81c9>(this)).base_GraphVisitor_0735,
                    Graph::Get_BlockIndex_const(
                        Assembler_GraphVisitor_81c9::input_graph(Self::Asm::<Assembler_GraphVisitor_81c9>(this)),
                        *goto_target,
                    ),
                ),
            );
            return true;
        }
        false
    }
}

pub type DeadCodeEliminationReducer_ca24 =
    DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>>;

impl DeadCodeEliminationReducer_ca24 {
    #[inline]
    pub unsafe fn turboshaft_ctor_00547(this: *mut Self) {
        UniformReducerAdapter_15e1::turboshaft_ctor_85a13(this as *mut UniformReducerAdapter_15e1);
        (*this).liveness_ = __Cr_optional_695cf::<
            FixedOpIndexSidetable<u8>,
            __optional_move_base_FixedOpIndexSidetable_Liveness_0,
        >::__Cr_new_5e35f();
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_ctor_Zone_ptr_Graph_ptr_26066(
            &raw mut (*this).branch_rewrite_targets_,
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
            Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
        );
        DeadCodeAnalysis::ctor(
            &raw mut (*this).analyzer_,
            Assembler_GraphVisitor_46d9::modifiable_input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
            Assembler_GraphVisitor_46d9::phase_zone(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
        );
    }

    #[inline]
    pub unsafe fn turboshaft_dtor_306a4(this: *mut Self) {
        DeadCodeAnalysis::dtor(&raw mut (*this).analyzer_);
        SparseOpIndexSideTable::<BlockIndex>::turboshaft_dtor_8d9b7(&raw mut (*this).branch_rewrite_targets_);
        __Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_dtor_c5995(&raw mut (*this).liveness_);
        UniformReducerAdapter_15e1::turboshaft_dtor_5e70d(this as *mut UniformReducerAdapter_15e1);
    }

    #[inline]
    pub unsafe fn turboshaft_Analyze_f3026(this: *mut Self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::temp!(t_1, pair_ddc6);
            DeadCodeAnalysis::Run_0(t_1.p(), &raw mut (*this).analyzer_);
            let a_2 = t_1.live();
            tuple_98a2::op_assign_eca1(
                &mut tie_a287(&raw mut (*this).liveness_, &raw mut (*this).branch_rewrite_targets_),
                a_2,
            );
        }
        StoreStoreEliminationReducer::<WasmJSLoweringReducer_a4ab>::Analyze(
            this as *mut StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>,
        );
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_820cb(
        this: *mut Self,
        ig_index: V<None_>,
        branch: *const BranchOp,
    ) -> V<None_> {
        if Self::turboshaft_TryRewriteBranch_OpIndex_c1663(this, ig_index.base) {
            return V::<None_>::Invalid();
        }
        DuplicationOptimizationReducer_4b8e::turboshaft_ReduceInputGraphBranch_V_None__BranchOp_ref_544c4(
            this as *mut DuplicationOptimizationReducer_4b8e,
            ig_index,
            branch,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphGoto_V_None__GotoOp_ref_e2d60(
        this: *mut Self,
        ig_index: V<None_>,
        gto: *const GotoOp,
    ) -> V<None_> {
        if Self::turboshaft_TryRewriteBranch_OpIndex_c1663(this, ig_index.base) {
            return V::<None_>::new();
        }
        V::<None_>::new_OpIndex(UniformReducerAdapter::<ValueNumberingReducer_5f26>::turboshaft_ReduceInputGraphGoto_OpIndex_GotoOp_ref_6e725(this as *mut UniformReducerAdapter<ValueNumberingReducer_5f26>, ig_index.base, gto))
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_a614(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AbortCSADcheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAbortCSADcheckContinuation::turboshaft_ReduceInputGraph_OpIndex_AbortCSADcheckOp_ref_b44f2(&mut UniformReducerAdapter_15e1_ReduceAbortCSADcheckContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AllocateOp_6090(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AllocateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAllocateContinuation::turboshaft_ReduceInputGraph_OpIndex_AllocateOp_ref_8fdd0(
            &mut UniformReducerAdapter_15e1_ReduceAllocateContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAnyConvertExternContinuation::turboshaft_ReduceInputGraph_OpIndex_AnyConvertExternOp_ref_4b342(&mut UniformReducerAdapter_15e1_ReduceAnyConvertExternContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ac84(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArgumentsLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArgumentsLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_ArgumentsLengthOp_ref_9e293(&mut UniformReducerAdapter_15e1_ReduceArgumentsLengthContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayAtomicRMWOp_a6ad(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArrayAtomicRMWContinuation::turboshaft_ReduceInputGraph_OpIndex_ArrayAtomicRMWOp_ref_b4c09(&mut UniformReducerAdapter_15e1_ReduceArrayAtomicRMWContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayGetOp_15d6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArrayGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArrayGetContinuation::turboshaft_ReduceInputGraph_OpIndex_ArrayGetOp_ref_0abf3(
            &mut UniformReducerAdapter_15e1_ReduceArrayGetContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArrayLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_ArrayLengthOp_ref_e6d32(&mut UniformReducerAdapter_15e1_ReduceArrayLengthContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArraySetOp_933a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ArraySetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceArraySetContinuation::turboshaft_ReduceInputGraph_OpIndex_ArraySetOp_ref_82f69(
            &mut UniformReducerAdapter_15e1_ReduceArraySetContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAssertNotNullContinuation::turboshaft_ReduceInputGraph_OpIndex_AssertNotNullOp_ref_9579c(&mut UniformReducerAdapter_15e1_ReduceAssertNotNullContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssumeMapOp_c10d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AssumeMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAssumeMapContinuation::turboshaft_ReduceInputGraph_OpIndex_AssumeMapOp_ref_545a1(&mut UniformReducerAdapter_15e1_ReduceAssumeMapContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AtomicRMWOp_d55b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAtomicRMWContinuation::turboshaft_ReduceInputGraph_OpIndex_AtomicRMWOp_ref_8d100(&mut UniformReducerAdapter_15e1_ReduceAtomicRMWContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_571f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const AtomicWord32PairOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceAtomicWord32PairContinuation::turboshaft_ReduceInputGraph_OpIndex_AtomicWord32PairOp_ref_f174d(&mut UniformReducerAdapter_15e1_ReduceAtomicWord32PairContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntBinopOp_6a70(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBigIntBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_BigIntBinopOp_ref_b1937(&mut UniformReducerAdapter_15e1_ReduceBigIntBinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_91a8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBigIntComparisonContinuation::turboshaft_ReduceInputGraph_OpIndex_BigIntComparisonOp_ref_7847e(&mut UniformReducerAdapter_15e1_ReduceBigIntComparisonContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntUnaryOp_a2ee(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BigIntUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBigIntUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_BigIntUnaryOp_ref_9182c(&mut UniformReducerAdapter_15e1_ReduceBigIntUnaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8bed(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceBitcastWord32PairToFloat64Continuation::turboshaft_ReduceInputGraph_OpIndex_BitcastWord32PairToFloat64Op_ref_ce943(&mut UniformReducerAdapter_15e1_ReduceBitcastWord32PairToFloat64Continuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_CallOp_ReduceCallContinuation_OpIndex_CallOp_ref_454_c676f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCallContinuation::turboshaft_ReduceInputGraph_OpIndex_CallOp_ref_ffb8d(
            &mut UniformReducerAdapter_15e1_ReduceCallContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCatchBlockBeginContinuation::turboshaft_ReduceInputGraph_OpIndex_CatchBlockBeginOp_ref_d3452(&mut UniformReducerAdapter_15e1_ReduceCatchBlockBeginContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOp_f177(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceChangeContinuation::turboshaft_ReduceInputGraph_OpIndex_ChangeOp_ref_5c075(
            &mut UniformReducerAdapter_15e1_ReduceChangeContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceChangeOrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_ChangeOrDeoptOp_ref_9639c(&mut UniformReducerAdapter_15e1_ReduceChangeOrDeoptContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_43f9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckEqualsInternalizedStringContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckEqualsInternalizedStringOp_ref_ceeae(&mut UniformReducerAdapter_15e1_ReduceCheckEqualsInternalizedStringContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckExceptionOp_0698(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckExceptionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckExceptionContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckExceptionOp_ref_f9d42(&mut UniformReducerAdapter_15e1_ReduceCheckExceptionContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d692(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckHomomorphicOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckHomomorphicContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckHomomorphicOp_ref_88ccb(&mut UniformReducerAdapter_15e1_ReduceCheckHomomorphicContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_eba7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckMaglevTypeContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckMaglevTypeOp_ref_72337(&mut UniformReducerAdapter_15e1_ReduceCheckMaglevTypeContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckMapsOp_f33a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckMapsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckMapsContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckMapsOp_ref_5f14f(&mut UniformReducerAdapter_15e1_ReduceCheckMapsContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0f11(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckTurboshaftTypeOfContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckTurboshaftTypeOfOp_ref_59bb9(&mut UniformReducerAdapter_15e1_ReduceCheckTurboshaftTypeOfContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckedClosureOp_d73e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CheckedClosureOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCheckedClosureContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckedClosureOp_ref_18403(&mut UniformReducerAdapter_15e1_ReduceCheckedClosureContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CommentOp_8959(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const CommentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCommentContinuation::turboshaft_ReduceInputGraph_OpIndex_CommentOp_ref_e7869(
            &mut UniformReducerAdapter_15e1_ReduceCommentContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceCompareMapsContinuation::turboshaft_ReduceInputGraph_OpIndex_CompareMapsOp_ref_90f20(&mut UniformReducerAdapter_15e1_ReduceCompareMapsContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ComparisonOp_39f2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ComparisonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceComparisonContinuation::turboshaft_ReduceInputGraph_OpIndex_ComparisonOp_ref_b34eb(&mut UniformReducerAdapter_15e1_ReduceComparisonContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConstantOp_2f22(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_ConstantOp_ref_baaa6(
            &mut UniformReducerAdapter_15e1_ReduceConstantContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToObjectContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToObjectOp_ref_aa8e1(&mut UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToObjectContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ab3e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOp_ref_5dad8(&mut UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c653(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOrDeoptOp_r_5e1aa(&mut UniformReducerAdapter_15e1_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConvertOp_7fc5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertOp_ref_944d4(
            &mut UniformReducerAdapter_15e1_ReduceConvertContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertUntaggedToJSPrimitiveContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertUntaggedToJSPrimitiveOp_ref_fb82b(&mut UniformReducerAdapter_15e1_ReduceConvertUntaggedToJSPrimitiveContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_12f4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceConvertWordToSmiOrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertWordToSmiOrDeoptOp_ref_11d3c(&mut UniformReducerAdapter_15e1_ReduceConvertWordToSmiOrDeoptContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation_OpIndex_DeadOp_ref_454_a5acf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDeadContinuation::turboshaft_ReduceInputGraph_OpIndex_DeadOp_ref_9946e(
            &mut UniformReducerAdapter_15e1_ReduceDeadContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDebugBreakContinuation::turboshaft_ReduceInputGraph_OpIndex_DebugBreakOp_ref_22c2e(&mut UniformReducerAdapter_15e1_ReduceDebugBreakContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugPrintOp_8a77(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DebugPrintOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDebugPrintContinuation::turboshaft_ReduceInputGraph_OpIndex_DebugPrintOp_ref_1f766(&mut UniformReducerAdapter_15e1_ReduceDebugPrintContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeIfOp_1444(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDeoptimizeIfContinuation::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeIfOp_ref_91201(&mut UniformReducerAdapter_15e1_ReduceDeoptimizeIfContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeOp_9404(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DeoptimizeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDeoptimizeContinuation::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeOp_ref_0c001(&mut UniformReducerAdapter_15e1_ReduceDeoptimizeContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DidntThrowOp_a9af(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DidntThrowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDidntThrowContinuation::turboshaft_ReduceInputGraph_OpIndex_DidntThrowOp_ref_c9304(&mut UniformReducerAdapter_15e1_ReduceDidntThrowContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_eec2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceDoubleArrayMinMaxContinuation::turboshaft_ReduceInputGraph_OpIndex_DoubleArrayMinMaxOp_ref_593f1(&mut UniformReducerAdapter_15e1_ReduceDoubleArrayMinMaxContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_553a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceEnsureWritableFastElementsContinuation::turboshaft_ReduceInputGraph_OpIndex_EnsureWritableFastElementsOp_ref_8e3a7(&mut UniformReducerAdapter_15e1_ReduceEnsureWritableFastElementsContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3d0e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ExternConvertAnyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceExternConvertAnyContinuation::turboshaft_ReduceInputGraph_OpIndex_ExternConvertAnyOp_ref_d5d42(&mut UniformReducerAdapter_15e1_ReduceExternConvertAnyContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FastApiCallOp_7cef(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FastApiCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFastApiCallContinuation::turboshaft_ReduceInputGraph_OpIndex_FastApiCallOp_ref_27dcb(&mut UniformReducerAdapter_15e1_ReduceFastApiCallContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f967(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFindOrderedHashEntryContinuation::turboshaft_ReduceInputGraph_OpIndex_FindOrderedHashEntryOp_ref_105db(&mut UniformReducerAdapter_15e1_ReduceFindOrderedHashEntryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ac54(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Float64SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloat64SameValueContinuation::turboshaft_ReduceInputGraph_OpIndex_Float64SameValueOp_ref_8371f(&mut UniformReducerAdapter_15e1_ReduceFloat64SameValueContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatBinopOp_8d60(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloatBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_FloatBinopOp_ref_33239(&mut UniformReducerAdapter_15e1_ReduceFloatBinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatIsOp_c3a1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FloatIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloatIsContinuation::turboshaft_ReduceInputGraph_OpIndex_FloatIsOp_ref_b6ad1(
            &mut UniformReducerAdapter_15e1_ReduceFloatIsContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFloatUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_FloatUnaryOp_ref_53870(&mut UniformReducerAdapter_15e1_ReduceFloatUnaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameConstantOp_0401(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFrameConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_FrameConstantOp_ref_acb2f(&mut UniformReducerAdapter_15e1_ReduceFrameConstantContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameStateOp_714a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const FrameStateOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceFrameStateContinuation::turboshaft_ReduceInputGraph_OpIndex_FrameStateOp_ref_6f665(&mut UniformReducerAdapter_15e1_ReduceFrameStateContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericBinopOp_5d16(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGenericBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_GenericBinopOp_ref_d9684(&mut UniformReducerAdapter_15e1_ReduceGenericBinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericUnopOp_8db8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GenericUnopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGenericUnopContinuation::turboshaft_ReduceInputGraph_OpIndex_GenericUnopOp_ref_fa220(&mut UniformReducerAdapter_15e1_ReduceGenericUnopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6b23(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGetContinuationPreservedEmbedderDataContinuation::turboshaft_ReduceInputGraph_OpIndex_GetContinuationPreservedEmbedderDataOp__ce07b(&mut UniformReducerAdapter_15e1_ReduceGetContinuationPreservedEmbedderDataContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalGetOp_067a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGlobalGetContinuation::turboshaft_ReduceInputGraph_OpIndex_GlobalGetOp_ref_3dc6b(&mut UniformReducerAdapter_15e1_ReduceGlobalGetContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalSetOp_0e99(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const GlobalSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceGlobalSetContinuation::turboshaft_ReduceInputGraph_OpIndex_GlobalSetOp_ref_01f08(&mut UniformReducerAdapter_15e1_ReduceGlobalSetContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsNullOp_1d05(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const IsNullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceIsNullContinuation::turboshaft_ReduceInputGraph_OpIndex_IsNullOp_ref_add37(
            &mut UniformReducerAdapter_15e1_ReduceIsNullContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceIsRootConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_IsRootConstantOp_ref_7ced6(&mut UniformReducerAdapter_15e1_ReduceIsRootConstantContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_JSStackCheckOp_1cd3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const JSStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceJSStackCheckContinuation::turboshaft_ReduceInputGraph_OpIndex_JSStackCheckOp_ref_0485c(&mut UniformReducerAdapter_15e1_ReduceJSStackCheckContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c502(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadDataViewElementContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadDataViewElementOp_ref_70eb1(&mut UniformReducerAdapter_15e1_ReduceLoadDataViewElementContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_27df(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadDictionaryFieldContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadDictionaryFieldOp_ref_fd399(&mut UniformReducerAdapter_15e1_ReduceLoadDictionaryFieldContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ef47(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadExternalPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadExternalPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadExternalPointerOp_ref_818be(&mut UniformReducerAdapter_15e1_ReduceLoadExternalPointerContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_63a1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadFieldByIndexContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadFieldByIndexOp_ref_6daba(&mut UniformReducerAdapter_15e1_ReduceLoadFieldByIndexContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadMessageOp_8ba0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadMessageContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadMessageOp_ref_00846(&mut UniformReducerAdapter_15e1_ReduceLoadMessageContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation_OpIndex_LoadOp_ref_454_d8a55(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadOp_ref_97c6b(
            &mut UniformReducerAdapter_15e1_ReduceLoadContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadRootRegisterContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadRootRegisterOp_ref_78ac8(&mut UniformReducerAdapter_15e1_ReduceLoadRootRegisterContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cfb2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadStackArgumentContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadStackArgumentOp_ref_d2427(&mut UniformReducerAdapter_15e1_ReduceLoadStackArgumentContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5069(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadStackPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadStackPointerOp_ref_8f4e2(&mut UniformReducerAdapter_15e1_ReduceLoadStackPointerContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2776(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadTrustedPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadTrustedPointerOp_ref_07557(&mut UniformReducerAdapter_15e1_ReduceLoadTrustedPointerContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f538(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const LoadTypedElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceLoadTypedElementContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadTypedElementOp_ref_495a9(&mut UniformReducerAdapter_15e1_ReduceLoadTypedElementContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_860f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMajorGCForCompilerTestingContinuation::turboshaft_ReduceInputGraph_OpIndex_MajorGCForCompilerTestingOp_ref_dc28c(&mut UniformReducerAdapter_15e1_ReduceMajorGCForCompilerTestingContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MakeTupleOp_c34e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MakeTupleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMakeTupleContinuation::turboshaft_ReduceInputGraph_OpIndex_MakeTupleOp_ref_78190(&mut UniformReducerAdapter_15e1_ReduceMakeTupleContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_288e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMaybeGrowFastElementsContinuation::turboshaft_ReduceInputGraph_OpIndex_MaybeGrowFastElementsOp_ref_68e70(&mut UniformReducerAdapter_15e1_ReduceMaybeGrowFastElementsContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryBarrierOp_15e3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryBarrierOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMemoryBarrierContinuation::turboshaft_ReduceInputGraph_OpIndex_MemoryBarrierOp_ref_782f5(&mut UniformReducerAdapter_15e1_ReduceMemoryBarrierContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryCopyOp_20fc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryCopyOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMemoryCopyContinuation::turboshaft_ReduceInputGraph_OpIndex_MemoryCopyOp_ref_11634(&mut UniformReducerAdapter_15e1_ReduceMemoryCopyContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryFillOp_a190(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const MemoryFillOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceMemoryFillContinuation::turboshaft_ReduceInputGraph_OpIndex_MemoryFillOp_ref_f3ae9(&mut UniformReducerAdapter_15e1_ReduceMemoryFillContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ad3f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNewArgumentsElementsContinuation::turboshaft_ReduceInputGraph_OpIndex_NewArgumentsElementsOp_ref_e1e78(&mut UniformReducerAdapter_15e1_ReduceNewArgumentsElementsContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewArrayOp_39bf(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NewArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNewArrayContinuation::turboshaft_ReduceInputGraph_OpIndex_NewArrayOp_ref_abf15(
            &mut UniformReducerAdapter_15e1_ReduceNewArrayContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNewConsStringContinuation::turboshaft_ReduceInputGraph_OpIndex_NewConsStringOp_ref_ce845(&mut UniformReducerAdapter_15e1_ReduceNewConsStringContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_NullOp_ReduceNullContinuation_OpIndex_NullOp_ref_454_66c28(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const NullOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceNullContinuation::turboshaft_ReduceInputGraph_OpIndex_NullOp_ref_164d3(
            &mut UniformReducerAdapter_15e1_ReduceNullContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceObjectIsNumericValueContinuation::turboshaft_ReduceInputGraph_OpIndex_ObjectIsNumericValueOp_ref_1bcf7(&mut UniformReducerAdapter_15e1_ReduceObjectIsNumericValueContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ObjectIsOp_3ca7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ObjectIsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceObjectIsContinuation::turboshaft_ReduceInputGraph_OpIndex_ObjectIsOp_ref_f689f(
            &mut UniformReducerAdapter_15e1_ReduceObjectIsContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceOsrValueContinuation::turboshaft_ReduceInputGraph_OpIndex_OsrValueOp_ref_2948e(
            &mut UniformReducerAdapter_15e1_ReduceOsrValueContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceOverflowCheckedBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedBinopOp_ref_9f24d(&mut UniformReducerAdapter_15e1_ReduceOverflowCheckedBinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3bfc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceOverflowCheckedUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedUnaryOp_ref_d3a3c(&mut UniformReducerAdapter_15e1_ReduceOverflowCheckedUnaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ParameterOp_49d4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ParameterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceParameterContinuation::turboshaft_ReduceInputGraph_OpIndex_ParameterOp_ref_c5528(&mut UniformReducerAdapter_15e1_ReduceParameterContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_PauseOp_ReducePauseContinuation_OpIndex_PauseOp_ref_454_47e9f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PauseOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePauseContinuation::turboshaft_ReduceInputGraph_OpIndex_PauseOp_ref_7f9da(
            &mut UniformReducerAdapter_15e1_ReducePauseContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePendingLoopPhiContinuation::turboshaft_ReduceInputGraph_OpIndex_PendingLoopPhiOp_ref_bcb1a(&mut UniformReducerAdapter_15e1_ReducePendingLoopPhiContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_PhiOp_ReducePhiContinuation_OpIndex_PhiOp_ref_454_31ce8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const PhiOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePhiContinuation::turboshaft_ReduceInputGraph_OpIndex_PhiOp_ref_64f95(
            &mut UniformReducerAdapter_15e1_ReducePhiContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReducePrepareForLoopContinuation::turboshaft_ReduceInputGraph_OpIndex_PrepareForLoopOp_ref_02749(&mut UniformReducerAdapter_15e1_ReducePrepareForLoopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4763(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceProcessWasmArgumentContinuation::turboshaft_ReduceInputGraph_OpIndex_ProcessWasmArgumentOp_ref_768c2(&mut UniformReducerAdapter_15e1_ReduceProcessWasmArgumentContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ProjectionOp_808a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ProjectionOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceProjectionContinuation::turboshaft_ReduceInputGraph_OpIndex_ProjectionOp_ref_afdb3(&mut UniformReducerAdapter_15e1_ReduceProjectionContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RetainOp_0de7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RetainOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRetainContinuation::turboshaft_ReduceInputGraph_OpIndex_RetainOp_ref_7d733(
            &mut UniformReducerAdapter_15e1_ReduceRetainContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceReturnContinuation::turboshaft_ReduceInputGraph_OpIndex_ReturnOp_ref_aa39b(
            &mut UniformReducerAdapter_15e1_ReduceReturnContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRootConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_RootConstantOp_ref_cb847(&mut UniformReducerAdapter_15e1_ReduceRootConstantContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RttCanonOp_f037(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const RttCanonOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRttCanonContinuation::turboshaft_ReduceInputGraph_OpIndex_RttCanonOp_ref_1705d(
            &mut UniformReducerAdapter_15e1_ReduceRttCanonContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceRuntimeAbortContinuation::turboshaft_ReduceInputGraph_OpIndex_RuntimeAbortOp_ref_06afa(&mut UniformReducerAdapter_15e1_ReduceRuntimeAbortContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SameValueOp_349b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SameValueOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSameValueContinuation::turboshaft_ReduceInputGraph_OpIndex_SameValueOp_ref_dfb9e(&mut UniformReducerAdapter_15e1_ReduceSameValueContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SelectOp_1982(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SelectOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSelectContinuation::turboshaft_ReduceInputGraph_OpIndex_SelectOp_ref_d4000(
            &mut UniformReducerAdapter_15e1_ReduceSelectContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSetContinuationPreservedEmbedderDataContinuation::turboshaft_ReduceInputGraph_OpIndex_SetContinuationPreservedEmbedderDataOp__11b5a(&mut UniformReducerAdapter_15e1_ReduceSetContinuationPreservedEmbedderDataContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4d9f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SetStackPointerOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSetStackPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_SetStackPointerOp_ref_a80a1(&mut UniformReducerAdapter_15e1_ReduceSetStackPointerContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation_OpIndex_ShiftOp_ref_454_0dfe4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceShiftContinuation::turboshaft_ReduceInputGraph_OpIndex_ShiftOp_ref_d02b6(
            &mut UniformReducerAdapter_15e1_ReduceShiftContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128BinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128BinopOp_ref_d839f(&mut UniformReducerAdapter_15e1_ReduceSimd128BinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_31b2(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ConstantOp_ref_9471d(&mut UniformReducerAdapter_15e1_ReduceSimd128ConstantContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1a5b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ExtractLaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ExtractLaneOp_ref_8a0e5(&mut UniformReducerAdapter_15e1_ReduceSimd128ExtractLaneContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f61a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128LaneMemoryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128LaneMemoryOp_ref_7d7b0(&mut UniformReducerAdapter_15e1_ReduceSimd128LaneMemoryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e2c1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128LoadPairDeinterleaveContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadPairDeinterleaveOp_ref_ea873(&mut UniformReducerAdapter_15e1_ReduceSimd128LoadPairDeinterleaveContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5b8b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128LoadTransformContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadTransformOp_ref_05457(&mut UniformReducerAdapter_15e1_ReduceSimd128LoadTransformContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1653(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128MoveLaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128MoveLaneOp_ref_33a7d(&mut UniformReducerAdapter_15e1_ReduceSimd128MoveLaneContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ReduceOp_72cc(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReduceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ReduceContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ReduceOp_ref_b71e3(&mut UniformReducerAdapter_15e1_ReduceSimd128ReduceContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bc84(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ReplaceLaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ReplaceLaneOp_ref_415d6(&mut UniformReducerAdapter_15e1_ReduceSimd128ReplaceLaneContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShiftOp_0b77(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ShiftContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ShiftOp_ref_06927(&mut UniformReducerAdapter_15e1_ReduceSimd128ShiftContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShuffleOp_7b95(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128ShuffleOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128ShuffleContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ShuffleOp_ref_ada8a(&mut UniformReducerAdapter_15e1_ReduceSimd128ShuffleContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128SplatOp_1098(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128SplatContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128SplatOp_ref_2b354(&mut UniformReducerAdapter_15e1_ReduceSimd128SplatContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TernaryOp_a7e5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128TernaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128TernaryOp_ref_19422(&mut UniformReducerAdapter_15e1_ReduceSimd128TernaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TestOp_609f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128TestOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128TestContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128TestOp_ref_f796c(&mut UniformReducerAdapter_15e1_ReduceSimd128TestContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128UnaryOp_a294(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd128UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd128UnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128UnaryOp_ref_cc543(&mut UniformReducerAdapter_15e1_ReduceSimd128UnaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256BinopOp_0780(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256BinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256BinopOp_ref_eb01e(&mut UniformReducerAdapter_15e1_ReduceSimd256BinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3d50(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ConstantOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ConstantOp_ref_4d916(&mut UniformReducerAdapter_15e1_ReduceSimd256ConstantContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7bc1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256Extract128LaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256Extract128LaneOp_ref_fc3b8(&mut UniformReducerAdapter_15e1_ReduceSimd256Extract128LaneContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9b32(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256LoadTransformContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256LoadTransformOp_ref_d8fbe(&mut UniformReducerAdapter_15e1_ReduceSimd256LoadTransformContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShiftOp_1953(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShiftOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ShiftContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ShiftOp_ref_f6409(&mut UniformReducerAdapter_15e1_ReduceSimd256ShiftContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufdOp_e84f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufdOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ShufdContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufdOp_ref_55461(&mut UniformReducerAdapter_15e1_ReduceSimd256ShufdContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufpsOp_9660(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256ShufpsOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256ShufpsContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufpsOp_ref_f0398(&mut UniformReducerAdapter_15e1_ReduceSimd256ShufpsContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256SplatOp_b768(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256SplatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256SplatContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256SplatOp_ref_2a7d0(&mut UniformReducerAdapter_15e1_ReduceSimd256SplatContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256TernaryOp_4a59(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256TernaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256TernaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256TernaryOp_ref_3181d(&mut UniformReducerAdapter_15e1_ReduceSimd256TernaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnaryOp_e394(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256UnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256UnaryOp_ref_8d206(&mut UniformReducerAdapter_15e1_ReduceSimd256UnaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnpackOp_0bb8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Simd256UnpackOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimd256UnpackContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256UnpackOp_ref_24b79(&mut UniformReducerAdapter_15e1_ReduceSimd256UnpackContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0a3a(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SimdPack128To256Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSimdPack128To256Continuation::turboshaft_ReduceInputGraph_OpIndex_SimdPack128To256Op_ref_ecd33(&mut UniformReducerAdapter_15e1_ReduceSimdPack128To256Continuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fab3(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStackPointerGreaterThanContinuation::turboshaft_ReduceInputGraph_OpIndex_StackPointerGreaterThanOp_ref_0f0a5(&mut UniformReducerAdapter_15e1_ReduceStackPointerGreaterThanContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StackSlotOp_f936(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StackSlotOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStackSlotContinuation::turboshaft_ReduceInputGraph_OpIndex_StackSlotOp_ref_c131d(&mut UniformReducerAdapter_15e1_ReduceStackSlotContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StaticAssertOp_03a6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StaticAssertOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStaticAssertContinuation::turboshaft_ReduceInputGraph_OpIndex_StaticAssertOp_ref_da464(&mut UniformReducerAdapter_15e1_ReduceStaticAssertContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7244(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreDataViewElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreDataViewElementContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreDataViewElementOp_ref_7c796(&mut UniformReducerAdapter_15e1_ReduceStoreDataViewElementContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreMessageOp_ee47(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreMessageOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreMessageContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreMessageOp_ref_ec9cf(&mut UniformReducerAdapter_15e1_ReduceStoreMessageContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation_OpIndex_StoreOp_ref_454_3ec1e(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StoreOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreOp_ref_7863f(
            &mut UniformReducerAdapter_15e1_ReduceStoreContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStoreTypedElementContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreTypedElementOp_ref_165d3(&mut UniformReducerAdapter_15e1_ReduceStoreTypedElementContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAsWtf16Op_2440(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAsWtf16Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringAsWtf16Continuation::turboshaft_ReduceInputGraph_OpIndex_StringAsWtf16Op_ref_03693(&mut UniformReducerAdapter_15e1_ReduceStringAsWtf16Continuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAtOp_0e72(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringAtContinuation::turboshaft_ReduceInputGraph_OpIndex_StringAtOp_ref_c9d5b(
            &mut UniformReducerAdapter_15e1_ReduceStringAtContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringComparisonContinuation::turboshaft_ReduceInputGraph_OpIndex_StringComparisonOp_ref_d61f6(&mut UniformReducerAdapter_15e1_ReduceStringComparisonContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringConcatOp_e8dd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringConcatOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringConcatContinuation::turboshaft_ReduceInputGraph_OpIndex_StringConcatOp_ref_0d344(&mut UniformReducerAdapter_15e1_ReduceStringConcatContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6fb4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringFromCodePointAtContinuation::turboshaft_ReduceInputGraph_OpIndex_StringFromCodePointAtOp_ref_3458a(&mut UniformReducerAdapter_15e1_ReduceStringFromCodePointAtContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringIndexOfOp_ee8f(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringIndexOfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringIndexOfContinuation::turboshaft_ReduceInputGraph_OpIndex_StringIndexOfOp_ref_a9db0(&mut UniformReducerAdapter_15e1_ReduceStringIndexOfContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringLengthOp_3c89(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_StringLengthOp_ref_15cc4(&mut UniformReducerAdapter_15e1_ReduceStringLengthContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c251(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringLocaleCompareIntlContinuation::turboshaft_ReduceInputGraph_OpIndex_StringLocaleCompareIntlOp_ref_a1cc8(&mut UniformReducerAdapter_15e1_ReduceStringLocaleCompareIntlContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fd6b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringOrOddballStrictEqualContinuation::turboshaft_ReduceInputGraph_OpIndex_StringOrOddballStrictEqualOp_ref_4c97e(&mut UniformReducerAdapter_15e1_ReduceStringOrOddballStrictEqualContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a475(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringPrepareForGetCodeUnitContinuation::turboshaft_ReduceInputGraph_OpIndex_StringPrepareForGetCodeUnitOp_ref_54b49(&mut UniformReducerAdapter_15e1_ReduceStringPrepareForGetCodeUnitContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringSliceOp_66ee(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSliceOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringSliceContinuation::turboshaft_ReduceInputGraph_OpIndex_StringSliceOp_ref_77608(&mut UniformReducerAdapter_15e1_ReduceStringSliceContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f146(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringSubstringOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringSubstringContinuation::turboshaft_ReduceInputGraph_OpIndex_StringSubstringOp_ref_769e9(&mut UniformReducerAdapter_15e1_ReduceStringSubstringContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e0b4(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StringToCaseIntlOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStringToCaseIntlContinuation::turboshaft_ReduceInputGraph_OpIndex_StringToCaseIntlOp_ref_becd5(&mut UniformReducerAdapter_15e1_ReduceStringToCaseIntlContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bf77(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructAtomicRMWOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStructAtomicRMWContinuation::turboshaft_ReduceInputGraph_OpIndex_StructAtomicRMWOp_ref_70a5f(&mut UniformReducerAdapter_15e1_ReduceStructAtomicRMWContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructGetOp_f5d6(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStructGetContinuation::turboshaft_ReduceInputGraph_OpIndex_StructGetOp_ref_cad55(&mut UniformReducerAdapter_15e1_ReduceStructGetContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructSetOp_bec5(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const StructSetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceStructSetContinuation::turboshaft_ReduceInputGraph_OpIndex_StructSetOp_ref_f225d(&mut UniformReducerAdapter_15e1_ReduceStructSetContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SwitchOp_0180(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const SwitchOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceSwitchContinuation::turboshaft_ReduceInputGraph_OpIndex_SwitchOp_ref_1e2cb(
            &mut UniformReducerAdapter_15e1_ReduceSwitchContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTaggedBitcastContinuation::turboshaft_ReduceInputGraph_OpIndex_TaggedBitcastOp_ref_79df9(&mut UniformReducerAdapter_15e1_ReduceTaggedBitcastContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TailCallOp_9b65(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TailCallOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTailCallContinuation::turboshaft_ReduceInputGraph_OpIndex_TailCallOp_ref_db4eb(
            &mut UniformReducerAdapter_15e1_ReduceTailCallContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceToNumberOrNumericContinuation::turboshaft_ReduceInputGraph_OpIndex_ToNumberOrNumericOp_ref_192a6(&mut UniformReducerAdapter_15e1_ReduceToNumberOrNumericContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8de9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTransitionAndStoreArrayElementContinuation::turboshaft_ReduceInputGraph_OpIndex_TransitionAndStoreArrayElementOp_ref_032b2(&mut UniformReducerAdapter_15e1_ReduceTransitionAndStoreArrayElementContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_db85(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTransitionElementsKindContinuation::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOp_ref_b68ea(&mut UniformReducerAdapter_15e1_ReduceTransitionElementsKindContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_56b7(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTransitionElementsKindOrCheckMapContinuation::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOrCheckMapOp_ref_4e7bf(&mut UniformReducerAdapter_15e1_ReduceTransitionElementsKindOrCheckMapContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TrapIfOp_9880(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TrapIfOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTrapIfContinuation::turboshaft_ReduceInputGraph_OpIndex_TrapIfOp_ref_64dbd(
            &mut UniformReducerAdapter_15e1_ReduceTrapIfContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
            ),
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToUntaggedContinuation::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToUntaggedOp_ref_c511b(&mut UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c446(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToWord32OrDeoptOp_re_404c9(&mut UniformReducerAdapter_15e1_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TryChangeOp_a66b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TryChangeOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTryChangeContinuation::turboshaft_ReduceInputGraph_OpIndex_TryChangeOp_ref_81e91(&mut UniformReducerAdapter_15e1_ReduceTryChangeContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_dc78(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const TypedArrayLengthOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceTypedArrayLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_TypedArrayLengthOp_ref_9e985(&mut UniformReducerAdapter_15e1_ReduceTypedArrayLengthContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_UnreachableOp_299b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const UnreachableOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceUnreachableContinuation::turboshaft_ReduceInputGraph_OpIndex_UnreachableOp_ref_7279b(&mut UniformReducerAdapter_15e1_ReduceUnreachableContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_719d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmAllocateArrayContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateArrayOp_ref_7061d(&mut UniformReducerAdapter_15e1_ReduceWasmAllocateArrayContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0629(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmAllocateStructOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmAllocateStructContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateStructOp_ref_b2429(&mut UniformReducerAdapter_15e1_ReduceWasmAllocateStructContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d77b(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmFXArgBufferContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmFXArgBufferOp_ref_e6723(&mut UniformReducerAdapter_15e1_ReduceWasmFXArgBufferContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_01a8(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmIncCoverageCounterContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmIncCoverageCounterOp_ref_a7c89(&mut UniformReducerAdapter_15e1_ReduceWasmIncCoverageCounterContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmRefFuncOp_70b1(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmRefFuncOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmRefFuncContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmRefFuncOp_ref_2fed5(&mut UniformReducerAdapter_15e1_ReduceWasmRefFuncContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmStackCheckOp_d730(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmStackCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmStackCheckContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmStackCheckOp_ref_53166(&mut UniformReducerAdapter_15e1_ReduceWasmStackCheckContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTrapOp_dbe9(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTrapOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTrapContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTrapOp_ref_e68a9(
            &mut UniformReducerAdapter_15e1_ReduceWasmTrapContinuation::new(
                this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>,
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
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTypeAnnotationContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTypeAnnotationOp_ref_d88c4(&mut UniformReducerAdapter_15e1_ReduceWasmTypeAnnotationContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCastOp_5000(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCastOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTypeCastContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCastOp_ref_32dd3(&mut UniformReducerAdapter_15e1_ReduceWasmTypeCastContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCheckOp_1baa(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WasmTypeCheckOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWasmTypeCheckContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCheckOp_ref_4cd8e(&mut UniformReducerAdapter_15e1_ReduceWasmTypeCheckContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c850(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WeakCollectionGetOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWeakCollectionGetContinuation::turboshaft_ReduceInputGraph_OpIndex_WeakCollectionGetOp_ref_179c2(&mut UniformReducerAdapter_15e1_ReduceWeakCollectionGetContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3a94(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word32PairBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord32PairBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Word32PairBinopOp_ref_92899(&mut UniformReducerAdapter_15e1_ReduceWord32PairBinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64Add3Op_0519(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64Add3Op,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord64Add3Continuation::turboshaft_ReduceInputGraph_OpIndex_Word64Add3Op_ref_479b2(&mut UniformReducerAdapter_15e1_ReduceWord64Add3Continuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8b18(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord64AddSub128BinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Word64AddSub128BinopOp_ref_94e76(&mut UniformReducerAdapter_15e1_ReduceWord64AddSub128BinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64MulWideOp_af4d(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const Word64MulWideOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWord64MulWideContinuation::turboshaft_ReduceInputGraph_OpIndex_Word64MulWideOp_ref_732c9(&mut UniformReducerAdapter_15e1_ReduceWord64MulWideContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_39fd(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWordBinopDeoptOnOverflowContinuation::turboshaft_ReduceInputGraph_OpIndex_WordBinopDeoptOnOverflowOp_ref_d2ec5(&mut UniformReducerAdapter_15e1_ReduceWordBinopDeoptOnOverflowContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordBinopOp_b6e0(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordBinopOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWordBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_WordBinopOp_ref_cee5a(&mut UniformReducerAdapter_15e1_ReduceWordBinopContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordUnaryOp_cf46(
        this: *mut Self,
        ig_index: OpIndex,
        op: *const WordUnaryOp,
    ) -> OpIndex {
        if *FixedOpIndexSidetable::<u8>::op_index(__Cr_optional_695cf::<FixedOpIndexSidetable<u8>, __optional_move_base_FixedOpIndexSidetable_Liveness_0>::__Cr_op_deref_6c06b(&raw mut (*this).liveness_), ig_index) == OperationState::kDead {
            return OpIndex::Invalid();
        }
        UniformReducerAdapter_15e1_ReduceWordUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_WordUnaryOp_ref_bcaeb(&mut UniformReducerAdapter_15e1_ReduceWordUnaryContinuation::new(this as *mut StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer_a4ab>>), ig_index, op)
    }

    #[inline]
    pub unsafe fn turboshaft_TryRewriteBranch_OpIndex_c1663(this: *mut Self, index: OpIndex) -> bool {
        let mut goto_target = std::ptr::null::<BlockIndex>();
        if SparseOpIndexSideTable::<BlockIndex>::contains(
            &raw const (*this).branch_rewrite_targets_,
            index,
            &raw mut goto_target,
        ) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_2ebf>>::turboshaft_Goto_Block_ptr_8ad21(
                &raw mut (*Self::Asm::<Assembler_GraphVisitor_46d9>(this))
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
                GraphVisitor::<MaglevAssertTypesReducer_48ed>::MapToNewGraph(
                    &raw const (*Self::Asm::<Assembler_GraphVisitor_46d9>(this)).base_GraphVisitor_d752,
                    Graph::Get_BlockIndex_const(
                        Assembler_GraphVisitor_46d9::input_graph(Self::Asm::<Assembler_GraphVisitor_46d9>(this)),
                        *goto_target,
                    ),
                ),
            );
            return true;
        }
        false
    }
}

impl<Next: Copy> DeadCodeEliminationReducer<Next> {
    #[inline]
    pub unsafe fn Asm<T: Copy>(this: *mut Self) -> *mut T { (this as *mut u8).sub(32) as *mut T }

    /// DeadCodeElimination can change the control flow in somewhat unexpected ways
    /// (ie, a block with a single predecessor in the input graph can end up with
    /// multiple predecessors in the output graph), so we prevent the CopyingPhase
    /// from automatically inlining blocks with a single predecessor when we run
    /// the DeadCodeEliminationReducer.
    #[inline]
    pub unsafe fn CanAutoInlineBlocksWithSinglePredecessor(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn turboshaft_Analyze_de2d5(this: *mut Self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::temp!(t_1, pair_ddc6);
            DeadCodeAnalysis::Run_0(t_1.p(), &raw mut (*this).analyzer_);
            let a_2 = t_1.live();
            tuple_98a2::op_assign_eca1(
                &mut tie_a287(&raw mut (*this).liveness_, &raw mut (*this).branch_rewrite_targets_),
                a_2,
            );
        }
    }
}

impl<T: Copy> DeadCodeEliminationReducer<StackCheckLoweringReducer<T>> {
    #[inline]
    pub unsafe fn IsLeafFunction(this: *const Self) -> bool {
        DeadCodeAnalysis::is_leaf_function(&raw const (*this).analyzer_)
    }
}
