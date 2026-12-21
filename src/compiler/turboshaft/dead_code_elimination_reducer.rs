// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/dead-code-elimination-reducer.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::array::array;
use crate::lib::optional::{OptionalMoveBaseOperationStateLiveness, optional};
use crate::lib::tuple::tie_with_2_args;
use crate::lib::utility::pair;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::List1GraphVisitor;
use crate::src::base::vector::Vector;
use crate::src::compiler::turboshaft::assembler::{
    AssembleOutputGraphCheckException, AssembleOutputGraphDidntThrow, AssembleOutputGraphSwitch, AssemblerData,
    AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, AssemblerMaglevAssertTypesReducer,
    AssemblerOpInterface, AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer,
    AssemblerOpInterfaceMaglevAssertTypesReducer, Destroy, EmitProjectionReducer, GraphEmitter,
    ReduceIfReachableParameter, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::copying_phase::{
    Asm, AssembleOutputGraphToNumberOrNumericClosure, Assembler, GraphVisitor, OutputGraphAssembler, ResolvePhi,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::index::{BlockIndex, None_, OpIndex, OptionalOpIndex, V};
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArrayAtomicRMWOp, ArrayGetOp, ArrayLengthOp,
    ArraySetOp, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicWord32PairOp, BigIntBinopOp, BigIntComparisonOp,
    BigIntUnaryOp, BitcastWord32PairToFloat64Op, BranchOp, CallOp, CallWith3Args, CatchBlockBeginOp, ChangeOp,
    ChangeOrDeoptOp, CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp,
    CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ConstantOp,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertOp,
    ConvertUntaggedToJSPrimitiveOp, ConvertWordToSmiOrDeoptOp, DeadOp, DebugBreakOp, DebugPrintOp, DeoptimizeIfOp,
    DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp,
    FindOrderedHashEntryOp, Float64SameValueOp, FloatBinopOp, FloatIsOp, FloatUnaryOp, FrameConstantOp, FrameStateOp,
    GenericBinopOp, GenericUnopOp, GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp,
    IsRootConstantOp, JSStackCheckOp, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp,
    LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp, Map, MaybeGrowFastElementsOp,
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
    Word64AddSub128BinopOp, Word64MulWideOp, WordBinopDeoptOnOverflowOp, WordBinopOp, WordUnaryOp, successor_blocks,
};
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::required_optimization_reducer::Construct_5;
use crate::src::compiler::turboshaft::sidetable::{FixedBlockSidetable, FixedOpIndexSidetable, SparseOpIndexSideTable};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    ReduceInputGraph, ReduceInputGraphArgumentsLengthOp, ReduceInputGraphAtomicWord32PairOp,
    ReduceInputGraphBigintBinopOp, ReduceInputGraphBigintComparisonOp, ReduceInputGraphBigintUnaryOp,
    ReduceInputGraphCatchBlockBeginOp, ReduceInputGraphCheckEqualsInternalizedStringOp,
    ReduceInputGraphCheckHomomorphicOp, ReduceInputGraphCheckMaglevTypeOp, ReduceInputGraphCheckMapsOp,
    ReduceInputGraphCheckedClosureOp, ReduceInputGraphCompareMapsOp, ReduceInputGraphConstantOp,
    ReduceInputGraphConvertJsPrimitiveToObjectOp, ReduceInputGraphConvertJsPrimitiveToUntaggedOp,
    ReduceInputGraphConvertJsPrimitiveToUntaggedOrDeoptOp, ReduceInputGraphConvertUntaggedToJsPrimitiveOp,
    ReduceInputGraphConvertWordToSmiOrDeoptOp, ReduceInputGraphDoubleArrayMinMaxOp,
    ReduceInputGraphEnsureWritableFastElementsOp, ReduceInputGraphFastApiCallOp,
    ReduceInputGraphFindOrderedHashEntryOp, ReduceInputGraphFloat64SameValueOp, ReduceInputGraphFloatIsOp,
    ReduceInputGraphGenericBinopOp, ReduceInputGraphGenericUnopOp,
    ReduceInputGraphGetContinuationPreservedEmbedderDataOp, ReduceInputGraphJsStackCheckOp,
    ReduceInputGraphLoadDataViewElementOp, ReduceInputGraphLoadDictionaryFieldOp, ReduceInputGraphLoadFieldByIndexOp,
    ReduceInputGraphLoadMessageOp, ReduceInputGraphLoadStackArgumentOp, ReduceInputGraphLoadTypedElementOp,
    ReduceInputGraphMaybeGrowFastElementsOp, ReduceInputGraphNewArgumentsElementsOp, ReduceInputGraphNewArrayOp,
    ReduceInputGraphNewConsStringOp, ReduceInputGraphObjectIsNumericValueOp, ReduceInputGraphRuntimeAbortOp,
    ReduceInputGraphSameValueOp, ReduceInputGraphSetContinuationPreservedEmbedderDataOp,
    ReduceInputGraphStoreDataViewElementOp, ReduceInputGraphStoreMessageOp, ReduceInputGraphStoreTypedElementOp,
    ReduceInputGraphStringAtOp, ReduceInputGraphStringComparisonOp, ReduceInputGraphStringConcatOp,
    ReduceInputGraphStringFromCodePointAtOp, ReduceInputGraphStringIndexOfOp, ReduceInputGraphStringLengthOp,
    ReduceInputGraphStringLocaleCompareIntlOp, ReduceInputGraphStringOrOddballStrictEqualOp,
    ReduceInputGraphStringPrepareForGetCodeUnitOp, ReduceInputGraphStringSliceOp, ReduceInputGraphStringSubstringOp,
    ReduceInputGraphStringToCaseIntlOp, ReduceInputGraphToNumberOrNumericOp,
    ReduceInputGraphTransitionAndStoreArrayElementOp, ReduceInputGraphTransitionElementsKindOp,
    ReduceInputGraphTransitionElementsKindOrCheckMapOp, ReduceInputGraphTypedArrayLengthOp,
    ReduceInputGraphWasmIncCoverageCounterOp, ReduceInputGraphWasmStackCheckOp, ReduceInputGraphWasmTrapOp,
    ReduceInputGraphWeakCollectionGetOp,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation, ReduceAllocateContinuation, ReduceAnyConvertExternContinuation,
    ReduceArgumentsLengthContinuation, ReduceArrayAtomicRMWContinuation, ReduceArrayGetContinuation,
    ReduceArrayLengthContinuation, ReduceArraySetContinuation, ReduceAssertNotNullContinuation,
    ReduceAssumeMapContinuation, ReduceAtomicRMWContinuation, ReduceAtomicWord32PairContinuation,
    ReduceBigIntBinopContinuation, ReduceBigIntComparisonContinuation, ReduceBigIntUnaryContinuation,
    ReduceBitcastWord32PairToFloat64Continuation, ReduceCallContinuation, ReduceCatchBlockBeginContinuation,
    ReduceChangeContinuation, ReduceChangeOrDeoptContinuation, ReduceCheckEqualsInternalizedStringContinuation,
    ReduceCheckExceptionContinuation, ReduceCheckHomomorphicContinuation, ReduceCheckMaglevTypeContinuation,
    ReduceCheckMapsContinuation, ReduceCheckTurboshaftTypeOfContinuation, ReduceCheckedClosureContinuation,
    ReduceCommentContinuation, ReduceCompareMapsContinuation, ReduceComparisonContinuation, ReduceComparisonWithLeft,
    ReduceConstantContinuation, ReduceConvertContinuation, ReduceConvertJSPrimitiveToObjectContinuation,
    ReduceConvertJSPrimitiveToUntaggedContinuation, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    ReduceConvertUntaggedToJSPrimitiveContinuation, ReduceConvertWordToSmiOrDeoptContinuation, ReduceDeadContinuation,
    ReduceDebugBreakContinuation, ReduceDebugPrintContinuation, ReduceDeoptimizeContinuation,
    ReduceDeoptimizeIfContinuation, ReduceDidntThrowContinuation, ReduceDoubleArrayMinMaxContinuation,
    ReduceEnsureWritableFastElementsContinuation, ReduceExternConvertAnyContinuation, ReduceFastApiCallContinuation,
    ReduceFindOrderedHashEntryContinuation, ReduceFloat64SameValueContinuation, ReduceFloatBinopContinuation,
    ReduceFloatIsContinuation, ReduceFloatUnaryContinuation, ReduceFrameConstantContinuation,
    ReduceFrameStateContinuation, ReduceGenericBinopContinuation, ReduceGenericUnopContinuation,
    ReduceGetContinuationPreservedEmbedderDataContinuation, ReduceGlobalGetContinuation, ReduceGlobalSetContinuation,
    ReduceInputGraphCall, ReduceInputGraphFrameStateWithOperation, ReduceInputGraphLoad,
    ReduceInputGraphOperationWithOp, ReduceInputGraphOperationWithOpTrapIfOp, ReduceInputGraphSelect,
    ReduceIsNullContinuation, ReduceIsRootConstantContinuation, ReduceJSStackCheckContinuation, ReduceLoadContinuation,
    ReduceLoadDataViewElementContinuation, ReduceLoadDictionaryFieldContinuation,
    ReduceLoadExternalPointerContinuation, ReduceLoadFieldByIndexContinuation, ReduceLoadMessageContinuation,
    ReduceLoadRootRegisterContinuation, ReduceLoadStackArgumentContinuation, ReduceLoadStackPointerContinuation,
    ReduceLoadTrustedPointerContinuation, ReduceLoadTypedElementContinuation,
    ReduceMajorGCForCompilerTestingContinuation, ReduceMakeTupleContinuation, ReduceMaybeGrowFastElementsContinuation,
    ReduceMemoryBarrierContinuation, ReduceMemoryCopyContinuation, ReduceMemoryFillContinuation,
    ReduceNewArgumentsElementsContinuation, ReduceNewArrayContinuation, ReduceNewConsStringContinuation,
    ReduceNullContinuation, ReduceObjectIsContinuation, ReduceObjectIsNumericValueContinuation, ReduceOperation,
    ReduceOperationWith10Args, ReduceOperationWith2Args, ReduceOperationWith2ArgsBool,
    ReduceOperationWith2ArgsByteArray, ReduceOperationWith2ArgsDeoptimizeParameters,
    ReduceOperationWith2ArgsExternalPointerTagRange, ReduceOperationWith2ArgsMapRef,
    ReduceOperationWith2ArgsModuleTypeIndex, ReduceOperationWith2ArgsRootIndex,
    ReduceOperationWith2ArgsSimd128ReduceOpKind, ReduceOperationWith2ArgsSimd128SplatOpKind,
    ReduceOperationWith2ArgsSimd128TestOpKind, ReduceOperationWith2ArgsSimd128UnaryOpKind,
    ReduceOperationWith2ArgsSimd256SplatOpKind, ReduceOperationWith2ArgsSimd256UnaryOpKind,
    ReduceOperationWith2ArgsStackCheckKind, ReduceOperationWith2ArgsStr, ReduceOperationWith2ArgsU32,
    ReduceOperationWith2ArgsU8, ReduceOperationWith2ArgsU8_2, ReduceOperationWith2ArgsU8_3,
    ReduceOperationWith2ArgsValueType, ReduceOperationWith2ArgsVector, ReduceOperationWith2ArgsWasmGlobal,
    ReduceOperationWith2Args_2, ReduceOperationWith2Args_3, ReduceOperationWith3Args,
    ReduceOperationWith3ArgsAllocationType, ReduceOperationWith3ArgsConvertOpKind, ReduceOperationWith3ArgsI32,
    ReduceOperationWith3ArgsObjectIsOpKind, ReduceOperationWith3ArgsOpIndex, ReduceOperationWith3ArgsOpIndexArrayType,
    ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind, ReduceOperationWith3ArgsOpIndexSimd256BinopOpKind,
    ReduceOperationWith3ArgsOpIndexSimd256ShiftOpKind, ReduceOperationWith3ArgsOpIndexSimd256UnpackOpKind,
    ReduceOperationWith3ArgsOpIndexU8, ReduceOperationWith3ArgsOpIndexVector,
    ReduceOperationWith3ArgsOpIndexWasmGlobal, ReduceOperationWith3ArgsOpIndexWord64MulWideOpKind,
    ReduceOperationWith3ArgsOpIndex_2, ReduceOperationWith3ArgsOpIndex_3, ReduceOperationWith3ArgsOptionalOpIndex,
    ReduceOperationWith3ArgsOptionalOpIndexWasmTypeCheckConfig, ReduceOperationWith3ArgsOverflowCheckedUnaryOpKind,
    ReduceOperationWith3ArgsSharedFlag, ReduceOperationWith3ArgsSimd128ExtractLaneOpKind,
    ReduceOperationWith3ArgsStructType, ReduceOperationWith3ArgsUntaggedKind, ReduceOperationWith3ArgsWordUnaryOpKind,
    ReduceOperationWith4Args, ReduceOperationWith4Args2OptionalOpIndexes, ReduceOperationWith4ArgsBool,
    ReduceOperationWith4ArgsJsPrimitiveKind, ReduceOperationWith4ArgsLoadOpKind, ReduceOperationWith4ArgsOpIndex,
    ReduceOperationWith4ArgsOpIndexSimd256TernaryOpKind, ReduceOperationWith4ArgsOptionalOpIndexCheckForNull,
    ReduceOperationWith4ArgsOptionalOpIndexValueType, ReduceOperationWith4ArgsOverflowCheckedBinopOpKind,
    ReduceOperationWith4ArgsRegisterRepresentation, ReduceOperationWith4ArgsRegisterRepresentationType,
    ReduceOperationWith4ArgsShiftOpKind, ReduceOperationWith4ArgsSimd128ReplaceLaneOpKind,
    ReduceOperationWith4ArgsSimd128ShuffleOpKind, ReduceOperationWith4ArgsTryChangeOpKind, ReduceOperationWith5Args,
    ReduceOperationWith5ArgsOpIndex, ReduceOperationWith5ArgsOpIndexChangeOrDeoptOpKind,
    ReduceOperationWith5ArgsOpIndexLoadOpKind, ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind,
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2, ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind,
    ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind, ReduceOperationWith6ArgsArrayType,
    ReduceOperationWith7ArgsOpIndex, ReduceOperationWith8Args, ReduceOperationWith8ArgsOptionalOpIndex,
    ReduceOperationWith8ArgsOptionalOpIndexOptionalOpIndex, ReduceOperationWith8ArgsValueType,
    ReduceOperationWith9Args, ReduceOperationWith9ArgsOptionalOpIndex, ReduceOperationWithArgs,
    ReduceOperationWithArgsAny, ReduceOperationWithArgsAtomicMemoryOrder, ReduceOperationWithArgsI32,
    ReduceOperationWithArgsOpIndex, ReduceOperationWithArgsOpIndex_2, ReduceOperationWithArgsOpIndex_3,
    ReduceOperationWithArgsOpIndex_4, ReduceOperationWithArgsRootIndex, ReduceOperationWithArgsStr,
    ReduceOperationWithArgsStr_2, ReduceOperationWithArgsStr_3, ReduceOperationWithArgsValueType, ReduceOperation_2,
    ReduceOperation_3, ReduceOperation_4, ReduceOperation_5, ReduceOperation_6, ReduceOperation_7, ReduceOperation_9,
    ReduceOsrValueContinuation, ReduceOverflowCheckedBinopContinuation, ReduceOverflowCheckedUnaryContinuation,
    ReduceParameterContinuation, ReducePauseContinuation, ReducePendingLoopPhiContinuation, ReducePhiContinuation,
    ReducePrepareForLoopContinuation, ReduceProcessWasmArgumentContinuation, ReduceProjectionContinuation,
    ReduceRetainContinuation, ReduceReturnContinuation, ReduceRootConstantContinuation, ReduceRttCanonContinuation,
    ReduceRuntimeAbortContinuation, ReduceSameValueContinuation, ReduceSelectContinuation,
    ReduceSetContinuationPreservedEmbedderDataContinuation, ReduceSetStackPointerContinuation, ReduceShiftContinuation,
    ReduceSimd128BinopContinuation, ReduceSimd128BinopWithLeft, ReduceSimd128ConstantContinuation,
    ReduceSimd128ExtractLaneContinuation, ReduceSimd128LaneMemoryContinuation,
    ReduceSimd128LoadPairDeinterleaveContinuation, ReduceSimd128LoadTransformContinuation,
    ReduceSimd128MoveLaneContinuation, ReduceSimd128ReduceContinuation, ReduceSimd128ReplaceLaneContinuation,
    ReduceSimd128ShiftContinuation, ReduceSimd128ShuffleContinuation, ReduceSimd128SplatContinuation,
    ReduceSimd128TernaryContinuation, ReduceSimd128TestContinuation, ReduceSimd128UnaryContinuation,
    ReduceSimd256BinopContinuation, ReduceSimd256ConstantContinuation, ReduceSimd256Extract128LaneContinuation,
    ReduceSimd256LoadTransformContinuation, ReduceSimd256PermqContinuation, ReduceSimd256ShiftContinuation,
    ReduceSimd256ShufdContinuation, ReduceSimd256ShufpsContinuation, ReduceSimd256SplatContinuation,
    ReduceSimd256TernaryContinuation, ReduceSimd256UnaryContinuation, ReduceSimd256UnpackContinuation,
    ReduceSimdPack128To256Continuation, ReduceStackPointerGreaterThanContinuation, ReduceStackSlotContinuation,
    ReduceStaticAssertContinuation, ReduceStoreContinuation, ReduceStoreDataViewElementContinuation,
    ReduceStoreMessageContinuation, ReduceStoreTypedElementContinuation, ReduceStringAsWtf16Continuation,
    ReduceStringAtContinuation, ReduceStringComparisonContinuation, ReduceStringConcatContinuation,
    ReduceStringFromCodePointAtContinuation, ReduceStringIndexOfContinuation, ReduceStringLengthContinuation,
    ReduceStringLocaleCompareIntlContinuation, ReduceStringOrOddballStrictEqualContinuation,
    ReduceStringPrepareForGetCodeUnitContinuation, ReduceStringSliceContinuation, ReduceStringSubstringContinuation,
    ReduceStringToCaseIntlContinuation, ReduceStructAtomicRMWContinuation, ReduceStructGetContinuation,
    ReduceStructSetContinuation, ReduceSwitchContinuation, ReduceTaggedBitcastContinuation, ReduceTailCallContinuation,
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
    ReduceWordBinopDeoptOnOverflowContinuation, ReduceWordBinopWithLeft, ReduceWordUnaryContinuation,
    UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::turboshaft::wasm_js_lowering_reducer::WasmJSLoweringReducer;
use crate::src::zone::zone::Zone;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor;
use rt::{Place as _, Ptr, Text as _};

// General overview
//
// DeadCodeAnalysis iterates the graph backwards to propagate liveness
// information. This information consists of the ControlState and the
// OperationState.
//
// OperationState reflects the liveness of operations. An operation is live if
//
//   1) The operation has the `is_required_when_unused()` property.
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
//                           | not_eliminatable  otherwise
//
// And if c' = Bi, then the BranchOp can be rewritten into GotoOp(Bi).
//
//                           | not_eliminatable  if Op is live
//            c' = [Op](c) = {
//                           | c                otherwise
//
//                           | Bk               if c = Bk
//       c' = [Merge i](c) = { Bi               if Merge i has no live phis
//                           | not_eliminatable  otherwise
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
    pub kind: ControlStateKind,
    pub block: BlockIndex,
}

/// Lattice:
///
///  not_eliminatable
///     /  |  \
///    B1 ... Bn
///     \  |  /
///    Unreachable
///
/// We use ControlState to propagate information during the analysis about how
/// branches can be rewritten. Read the values like this:
/// - not_eliminatable: We cannot rewrite a branch, because we need the control
/// flow (e.g. because we have seen live operations on either branch or need
/// the phi at the merge).
/// - Bj: Control can be rewritten to go directly to Block Bj, because all
/// paths to that block are free of live operations.
/// - Unreachable: This is the bottom element and it represents that we haven't
/// seen anything live yet and are free to rewrite branches to any block
/// reachable from the current block.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ControlStateKind {
    Unreachable,
    Block,
    NotEliminatable,
}

impl ControlState {
    #[inline]
    pub unsafe fn not_eliminatable() -> Self { Self::new(ControlStateKind::NotEliminatable, BlockIndex::invalid()) }

    #[inline]
    pub unsafe fn block(block: BlockIndex) -> Self { Self::new(ControlStateKind::Block, block) }

    #[inline]
    pub unsafe fn unreachable() -> Self { Self::new(ControlStateKind::Unreachable, BlockIndex::invalid()) }

    #[inline]
    pub unsafe fn new(kind: ControlStateKind, block: BlockIndex) -> Self { Self { kind, block } }

    #[inline]
    pub unsafe fn least_upper_bound(lhs: Self, rhs: Ptr<Self>) -> Self {
        match lhs.kind {
            ControlStateKind::Unreachable => *rhs,
            ControlStateKind::Block => {
                if matches!(rhs.kind, ControlStateKind::Unreachable) {
                    return lhs;
                }
                if matches!(rhs.kind, ControlStateKind::NotEliminatable) {
                    return *rhs;
                }
                if lhs.block.eq(rhs.block) {
                    return lhs;
                }
                Self::not_eliminatable()
            }
            ControlStateKind::NotEliminatable => lhs,
        }
    }
}

#[inline]
pub unsafe fn eq(lhs: ControlState, rhs: ControlState) -> bool {
    if lhs.kind != rhs.kind {
        return false;
    }
    if matches!(lhs.kind, ControlStateKind::Block) {
        rt::dcheck!(matches!(rhs.kind, ControlStateKind::Block));
        return lhs.block.eq(rhs.block);
    }
    true
}

#[inline]
pub unsafe fn ne(lhs: ControlState, rhs: ControlState) -> bool { !eq(lhs, rhs) }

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
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OperationStateLiveness {
    Dead,
    Live,
}

impl OperationStateLiveness {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Live as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl OperationState {
    #[inline]
    pub unsafe fn least_upper_bound(
        lhs: OperationStateLiveness,
        rhs: OperationStateLiveness,
    ) -> OperationStateLiveness {
        const { assert!(OperationStateLiveness::Dead as i32 == 0 && OperationStateLiveness::Live as i32 == 1) };
        OperationStateLiveness::from_raw((lhs as i32 | rhs as i32) as u8)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeAnalysis {
    pub graph: Ptr<Graph>,
    pub liveness: FixedOpIndexSidetable<OperationStateLiveness>,
    pub entry_control_state: FixedBlockSidetable<ControlState>,
    pub rewritable_branch_targets: SparseOpIndexSideTable<BlockIndex>,
    /// The stack check at function entry of leaf functions can be eliminated, as
    /// it is guaranteed that another stack check will be hit eventually. This flag
    /// records if the current function is a leaf function.
    pub is_leaf_function: bool,
}

impl DeadCodeAnalysis {
    #[inline]
    pub unsafe fn destroy(&self) { self.rewritable_branch_targets.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, graph: Ptr<Graph>, phase_zone: Ptr<Zone>) {
        self.m().graph = graph;
        self.m().liveness = FixedOpIndexSidetable::with_default_value(
            graph.op_id_count() as usize,
            OperationStateLiveness::Dead,
            phase_zone,
            graph,
        );
        self.m().entry_control_state = FixedBlockSidetable::with_initial_value(
            graph.block_count() as usize,
            ControlState::unreachable(),
            phase_zone,
        );
        self.rewritable_branch_targets.construct(phase_zone, graph);
        self.m().is_leaf_function = true;
    }

    #[inline]
    pub unsafe fn run(
        &self,
        ret: Ptr<pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>>,
    ) {
        let mut unprocessed_count = self.graph.block_count();
        while unprocessed_count > 0 {
            let block_index = BlockIndex::with_id(unprocessed_count.wrapping_sub(1));
            unprocessed_count = unprocessed_count.wrapping_sub(1);
            let block = self.graph.get_block_index_mut(block_index);
            self.process_block(block, unprocessed_count.p());
        }
        ret.construct_with_u1(self.liveness.p(), self.rewritable_branch_targets.p());
    }

    #[inline]
    pub unsafe fn process_block(&self, block: Ptr<Block>, unprocessed_count: Ptr<u32>) {
        rt::object!(SmallVector<Ptr<Block>, 4>, mut successors = successor_blocks(block.last_operation_mut(self.graph)));
        let mut control_state = ControlState::unreachable();
        let mut i: usize = 0;
        while i < successors.size() {
            let r = self.entry_control_state.index_mut((*successors.index_mut(i)).index());
            control_state = ControlState::least_upper_bound(control_state, r);
            i += 1;
        }
        // If control_state == ControlState::Block(b), then the merge block b is
        // reachable through every path starting at the current block without any
        // live operations.

        let op_range = self.graph.operation_indices(block);
        let mut has_live_phis = false;
        let it = op_range.end();
        while it.ne(op_range.begin()) {
            it.dec();
            let index = it.deref();
            let op = self.graph.get_mut(index);
            let mut op_state = *self.liveness.index_mut(index);
            if op.is::<{ OperationT::<DeadOp>::OPCODE as u8 }>() {
                // Operation is already recognized as dead by a previous analysis.
                // DCHECK_EQ(op_state, OperationState::Dead);
            } else if op.is::<{ OperationT::<CallOp>::OPCODE as u8 }>() {
                // The function contains a call, so it's not a leaf function.
                self.m().is_leaf_function = false;
            } else if op.is::<{ OperationT::<BranchOp>::OPCODE as u8 }>()
                || op.is::<{ OperationT::<GotoOp>::OPCODE as u8 }>()
            {
                if ne(control_state, ControlState::not_eliminatable()) {
                    // Branch is still dead.
                    // DCHECK_EQ(op_state, OperationState::Dead);
                    // If we know a target block we can rewrite into a goto.
                    if matches!(control_state.kind, ControlStateKind::Block) {
                        let target = control_state.block;
                        // DCHECK(target.valid());
                        *self.rewritable_branch_targets.index(index).m() = target;
                    }
                } else {
                    // Branch is live. We cannot rewrite it.
                    op_state = OperationStateLiveness::Live;
                    self.rewritable_branch_targets.remove(index);
                }
            } else if op.is_required_when_unused() {
                op_state = OperationStateLiveness::Live;
            } else if op.is::<{ OperationT::<PhiOp>::OPCODE as u8 }>() {
                has_live_phis = has_live_phis || matches!(op_state, OperationStateLiveness::Live);
                if block.is_loop() {
                    let phi = (*op).cast::<PhiOp>();
                    // Check if the operation state of the input coming from the backedge
                    // changes the liveness of the phi. In that case, trigger a revisit of
                    // the loop.
                    if (*self.liveness.index_mut(*phi.inputs_phi_op().index(PhiOp::LOOP_PHI_BACK_EDGE_INDEX)) as i32)
                        < op_state as i32
                    {
                        let backedge = block.last_predecessor();
                        // Revisit the loop by increasing the {unprocessed_count} to include
                        // all blocks of the loop.
                        *unprocessed_count.m() = (*unprocessed_count).max(backedge.index().id().wrapping_add(1));
                    }
                }
            }
            // TODO(nicohartmann@): Handle Stack Guards to allow elimination of
            // otherwise empty loops.
            //
            // if(const CallOp* call = op.try_cast<CallOp>()) {
            //   if(std::string(call->descriptor->descriptor->debug_name())
            //     == "StackGuard") {
            //       DCHECK_EQ(op_state, OperationState::Live);
            //       op_state = OperationState::kWeakLive;
            //     }
            // }

            // DCHECK_LE(liveness[index], op_state);
            // If everything is still dead. We don't need to update anything.
            if matches!(op_state, OperationStateLiveness::Dead) {
                continue;
            }
            // We have a live operation.
            *self.liveness.index_mut(index).m() = op_state;
            let range = op.inputs();
            for input in rt::values(range.begin(), range.end()) {
                let old_input_state = *self.liveness.index_mut(input);
                let new_input_state = OperationState::least_upper_bound(old_input_state, op_state);
                *self.liveness.index_mut(input).m() = new_input_state;
            }
            if matches!(op_state, OperationStateLiveness::Live) && ne(control_state, ControlState::not_eliminatable()) {
                // This block has live operations, which means that we can't skip it.
                // Reset the ControlState to not_eliminatable.
                control_state = ControlState::not_eliminatable();
            }
        }
        // If this block is a merge and we don't have any live phis, it is a
        // potential target for branch redirection.
        if block.is_merge() {
            if !has_live_phis {
                if !matches!(control_state.kind, ControlStateKind::Block) {
                    control_state = ControlState::block(block.index());
                }
            }
        } else if block.is_loop() {
            // If this is a loop, we reset the control state to avoid jumps into the
            // middle of the loop. In particular, this is required to prevent
            // introducing new backedges when blocks towards the end of the loop body
            // want to jump to a block at the beginning (past the header).
            control_state = ControlState::not_eliminatable();
            if ne(*self.entry_control_state.index_mut(block.index()), control_state) {
                let backedge = block.last_predecessor();
                // DCHECK_NOT_NULL(backedge);
                // Revisit the loop by increasing the {unprocessed_count} to include
                // all blocks of the loop.
                *unprocessed_count.m() = (*unprocessed_count).max(backedge.index().id().wrapping_add(1));
            }
        }
        *self.entry_control_state.index_mut(block.index()).m() = control_state;
    }

    #[inline]
    pub unsafe fn is_leaf_function(&self) -> bool { self.is_leaf_function }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeadCodeEliminationReducer<Next> {
    pub base: UniformReducerAdapter<Next>,
    pub liveness: optional<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>,
    pub branch_rewrite_targets: SparseOpIndexSideTable<BlockIndex>,
    pub analyzer: DeadCodeAnalysis,
}

rt::derives!([Next: Copy] DeadCodeEliminationReducer<Next>, base: UniformReducerAdapter<Next>);

impl<Next: Copy> DeadCodeEliminationReducer<Next> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        UniformReducerAdapter<Next>: Destroy,
    {
        self.analyzer.destroy();
        self.branch_rewrite_targets.destroy();
        self.liveness.destroy_2();
        <UniformReducerAdapter<Next> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    /// DeadCodeElimination can change the control flow in somewhat unexpected ways
    /// (ie, a block with a single predecessor in the input graph can end up with
    /// multiple predecessors in the output graph), so we prevent the CopyingPhase
    /// from automatically inlining blocks with a single predecessor when we run
    /// the DeadCodeEliminationReducer.
    #[inline]
    pub unsafe fn can_auto_inline_blocks_with_single_predecessor(&self) -> bool { false }

    #[inline]
    pub unsafe fn analyze(&self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        rt::object!(
            pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>,
            t = self.analyzer.run()
        );
        Ptr::to(&mut tie_with_2_args(self.liveness.p(), self.branch_rewrite_targets.p())).assign_pair(t);
    }
}

impl DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>> {
    #[inline]
    pub unsafe fn construct(&self) {
        UniformReducerAdapter::<StackCheckLoweringReducer<GrowableStacksReducer>>::construct(self);
        self.m().liveness =
            optional::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::new();
        self.branch_rewrite_targets.construct(
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(),
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().input_graph(),
        );
        self.analyzer.construct(
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().modifiable_input_graph(),
            self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>().phase_zone(),
        );
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        if self.try_rewrite_branch(ig_index.base) {
            return V::invalid();
        }
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
                >,
            >,
        >::reduce_input_graph_branch(self, ig_index, branch)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto(&self, ig_index: V<None_>, gto: Ptr<GotoOp>) -> V<None_> {
        if self.try_rewrite_branch(ig_index.base) {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>,
        >::reduce_input_graph_goto::<
            DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>,
        >(self, ig_index.base, gto))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_growable_stacks_reducer_store_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreContinuation::<StackCheckLoweringReducer<GrowableStacksReducer>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor, DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>, StackCheckLoweringReducer<GrowableStacksReducer>, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_growable_stacks_reducer_trap_if_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TrapIfOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTrapIfContinuation::<StackCheckLoweringReducer<GrowableStacksReducer>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>, AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer, List1GraphVisitor, DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>, StackCheckLoweringReducer<GrowableStacksReducer>, ValueNumberingReducer<AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn try_rewrite_branch(&self, index: OpIndex) -> bool {
        let mut goto_target = Ptr::<BlockIndex>::null();
        if self.branch_rewrite_targets.contains(index, goto_target.p()) {
            rt::base_after!(
                self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceDeadCodeEliminationReducerStackCheckLoweringReducer
            )
            .goto(
                rt::base_after!(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>(),
                    AssemblerData,
                    GraphVisitor<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>
                )
                .map_to_new_graph(
                    self.asm::<AssemblerDeadCodeEliminationReducerStackCheckLoweringReducer>()
                        .input_graph()
                        .get_block_index(*goto_target),
                ),
            );
            return true;
        }
        false
    }
}

impl DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>> {
    #[inline]
    pub unsafe fn construct(&self) {
        UniformReducerAdapter::<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>::construct(self);
        self.m().liveness =
            optional::<FixedOpIndexSidetable<OperationStateLiveness>, OptionalMoveBaseOperationStateLiveness>::new();
        self.branch_rewrite_targets.construct(
            self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone(),
            self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph(),
        );
        self.analyzer.construct(
            self.asm::<AssemblerMaglevAssertTypesReducer>().modifiable_input_graph(),
            self.asm::<AssemblerMaglevAssertTypesReducer>().phase_zone(),
        );
    }

    #[inline]
    pub unsafe fn analyze_emit_projection_reducer(&self) {
        // TODO(nicohartmann@): We might want to make this a flag.
        {
            rt::object!(
                pair<FixedOpIndexSidetable<OperationStateLiveness>, SparseOpIndexSideTable<BlockIndex>>,
                t = self.analyzer.run()
            );
            Ptr::to(&mut tie_with_2_args(self.liveness.p(), self.branch_rewrite_targets.p())).assign_pair(t);
        }
        StoreStoreEliminationReducer::<WasmJSLoweringReducer>::analyze(self);
    }

    #[inline]
    pub unsafe fn reduce_input_graph_branch(&self, ig_index: V<None_>, branch: Ptr<BranchOp>) -> V<None_> {
        if self.try_rewrite_branch(ig_index.base) {
            return V::invalid();
        }
        DuplicationOptimizationReducer::<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>,
            >,
        >::reduce_input_graph_branch(self, ig_index, branch)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_goto(&self, ig_index: V<None_>, gto: Ptr<GotoOp>) -> V<None_> {
        if self.try_rewrite_branch(ig_index.base) {
            return V::new();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceMaglevAssertTypesReducer>>::reduce_input_graph_goto::<MaglevAssertTypesReducer>(self, ig_index.base, gto))
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_code_elimination_reducer_store_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreContinuation::<
            StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_emit_projection_reducer(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_code_elimination_reducer_trap_if_op(
        &self,
        ig_index: OpIndex,
        op: Ptr<TrapIfOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTrapIfContinuation::<
            StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>,
        >::new(self.p().cast()))
        .reduce_input_graph_assembler(ig_index, op)
    }

    #[inline]
    pub unsafe fn try_rewrite_branch(&self, index: OpIndex) -> bool {
        let mut goto_target = Ptr::<BlockIndex>::null();
        if self.branch_rewrite_targets.contains(index, goto_target.p()) {
            rt::base_after!(
                self.asm::<AssemblerMaglevAssertTypesReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMaglevAssertTypesReducer
            )
            .goto(
                rt::base_after!(
                    self.asm::<AssemblerMaglevAssertTypesReducer>(),
                    AssemblerData,
                    GraphVisitor<MaglevAssertTypesReducer>
                )
                .map_to_new_graph(
                    self.asm::<AssemblerMaglevAssertTypesReducer>().input_graph().get_block_index(*goto_target),
                ),
            );
            return true;
        }
        false
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>> as Construct_5: construct(&self) = Self::construct);
rt::forward!(DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>> as Construct_5: construct(&self) = Self::construct);

impl<T: Copy> DeadCodeEliminationReducer<StackCheckLoweringReducer<T>> {
    #[inline]
    pub unsafe fn reduce_input_graph_operation<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<AbortCSADcheckOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsOpIndex_3<
                OpIndex,
                ReduceAbortCSADcheckContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAbortCSADcheckContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_allocate_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<AllocateOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsAllocationType<
                OpIndex,
                ReduceAllocateContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAllocateContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_any_convert_extern_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<AnyConvertExternOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsSharedFlag<
                OpIndex,
                ReduceAnyConvertExternContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAnyConvertExternContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_arguments_length_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArgumentsLengthOp>,
    ) -> OpIndex
    where
        ReduceArgumentsLengthContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphArgumentsLengthOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArgumentsLengthContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_atomic_rmw_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArrayAtomicRMWOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith8ArgsOptionalOpIndex<
                OpIndex,
                OpIndex,
                OpIndex,
                OptionalOpIndex,
                ReduceArrayAtomicRMWContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArrayAtomicRMWContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_get_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArrayGetOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith6ArgsArrayType<
                OpIndex,
                OpIndex,
                ReduceArrayGetContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArrayGetContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_length_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArrayLengthOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsOptionalOpIndexCheckForNull<
                OpIndex,
                OptionalOpIndex,
                ReduceArrayLengthContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArrayLengthContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_set_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ArraySetOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith8ArgsValueType<
                OpIndex,
                OpIndex,
                OpIndex,
                ReduceArraySetContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceArraySetContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assert_not_null_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<AssertNotNullOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsOptionalOpIndexValueType<
                OpIndex,
                OptionalOpIndex,
                ReduceAssertNotNullContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAssertNotNullContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assume_map_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<AssumeMapOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsMapRef<
                OpIndex,
                ReduceAssumeMapContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAssumeMapContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_rmw_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<AtomicRMWOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith9Args<
                OpIndex,
                OpIndex,
                OptionalOpIndex,
                ReduceAtomicRMWContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAtomicRMWContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_word32_pair_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<AtomicWord32PairOp>,
    ) -> OpIndex
    where
        ReduceAtomicWord32PairContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphAtomicWord32PairOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceAtomicWord32PairContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_atomic_word32_pair_op::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_binop_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<BigIntBinopOp>,
    ) -> OpIndex
    where
        ReduceBigIntBinopContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphBigintBinopOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBigIntBinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_comparison_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<BigIntComparisonOp>,
    ) -> OpIndex
    where
        ReduceBigIntComparisonContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphBigintComparisonOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBigIntComparisonContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_unary_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<BigIntUnaryOp>,
    ) -> OpIndex
    where
        ReduceBigIntUnaryContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphBigintUnaryOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBigIntUnaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bitcast_word32_pair_to_float64_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<BitcastWord32PairToFloat64Op>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2Args<
                OpIndex,
                ReduceBitcastWord32PairToFloat64Continuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceBitcastWord32PairToFloat64Continuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_call_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CallOp>,
    ) -> OpIndex
    where
        UniformReducerAdapter<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCall<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCallContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, (), ()>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_catch_block_begin_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CatchBlockBeginOp>,
    ) -> OpIndex
    where
        ReduceCatchBlockBeginContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCatchBlockBeginOp<(), (), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCatchBlockBeginContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, (), ()>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ChangeOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5Args<
                OpIndex,
                RegisterRepresentation,
                RegisterRepresentation,
                ReduceChangeContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceChangeContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ChangeOrDeoptOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5ArgsOpIndexChangeOrDeoptOpKind<
                OpIndex,
                OpIndex,
                ReduceChangeOrDeoptContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceChangeOrDeoptContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_equals_internalized_string_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckEqualsInternalizedStringOp>,
    ) -> OpIndex
    where
        ReduceCheckEqualsInternalizedStringContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCheckEqualsInternalizedStringOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckEqualsInternalizedStringContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_exception_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckExceptionOp>,
    ) -> OpIndex
    where
        GraphVisitor<W>: AssembleOutputGraphCheckException,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckExceptionContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_homomorphic_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckHomomorphicOp>,
    ) -> OpIndex
    where
        ReduceCheckHomomorphicContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCheckHomomorphicOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckHomomorphicContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maglev_type_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckMaglevTypeOp>,
    ) -> OpIndex
    where
        ReduceCheckMaglevTypeContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCheckMaglevTypeOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckMaglevTypeContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maps_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckMapsOp>,
    ) -> OpIndex
    where
        ReduceCheckMapsContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCheckMapsOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckMapsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_turboshaft_type_of_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckTurboshaftTypeOfOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsRegisterRepresentationType<
            ReduceCheckTurboshaftTypeOfContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckTurboshaftTypeOfContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_checked_closure_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CheckedClosureOp>,
    ) -> OpIndex
    where
        ReduceCheckedClosureContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCheckedClosureOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCheckedClosureContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comment_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CommentOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsStr_2<
            ReduceCommentContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCommentContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_compare_maps_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<CompareMapsOp>,
    ) -> OpIndex
    where
        ReduceCompareMapsContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphCompareMapsOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceCompareMapsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comparison_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ComparisonOp>,
    ) -> OpIndex
    where
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >: ReduceComparisonWithLeft,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceComparisonContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_op_index_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_constant_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConstantOp>,
    ) -> OpIndex
    where
        ReduceConstantContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphConstantOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConstantContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_constant_op::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_object_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertJSPrimitiveToObjectOp>,
    ) -> OpIndex
    where
        ReduceConvertJSPrimitiveToObjectContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphConvertJsPrimitiveToObjectOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertJSPrimitiveToObjectContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertJSPrimitiveToUntaggedOp>,
    ) -> OpIndex
    where
        ReduceConvertJSPrimitiveToUntaggedContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphConvertJsPrimitiveToUntaggedOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertJSPrimitiveToUntaggedOrDeoptOp>,
    ) -> OpIndex
    where
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphConvertJsPrimitiveToUntaggedOrDeoptOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsConvertOpKind<
                OpIndex,
                ReduceConvertContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_untagged_to_js_primitive_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertUntaggedToJSPrimitiveOp>,
    ) -> OpIndex
    where
        ReduceConvertUntaggedToJSPrimitiveContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphConvertUntaggedToJsPrimitiveOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertUntaggedToJSPrimitiveContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_word_to_smi_or_deopt_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ConvertWordToSmiOrDeoptOp>,
    ) -> OpIndex
    where
        ReduceConvertWordToSmiOrDeoptContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphConvertWordToSmiOrDeoptOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceConvertWordToSmiOrDeoptContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<DeadOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation_7<
            ReduceDeadContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDeadContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_break_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<DebugBreakOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation_4<
            ReduceDebugBreakContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDebugBreakContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_print_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<DebugPrintOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOptionalOpIndex<
            ReduceDebugPrintContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDebugPrintContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_if_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<DeoptimizeIfOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsBool<
                OpIndex,
                OpIndex,
                ReduceDeoptimizeIfContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDeoptimizeIfContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<DeoptimizeOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsDeoptimizeParameters<
                OpIndex,
                ReduceDeoptimizeContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDeoptimizeContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_didnt_throw_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<DidntThrowOp>,
    ) -> OpIndex
    where
        GraphVisitor<W>: AssembleOutputGraphDidntThrow,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDidntThrowContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_double_array_min_max_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<DoubleArrayMinMaxOp>,
    ) -> OpIndex
    where
        ReduceDoubleArrayMinMaxContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphDoubleArrayMinMaxOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceDoubleArrayMinMaxContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_ensure_writable_fast_elements_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<EnsureWritableFastElementsOp>,
    ) -> OpIndex
    where
        ReduceEnsureWritableFastElementsContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphEnsureWritableFastElementsOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceEnsureWritableFastElementsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_extern_convert_any_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ExternConvertAnyOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsBool<
                OpIndex,
                ReduceExternConvertAnyContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceExternConvertAnyContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_fast_api_call_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<FastApiCallOp>,
    ) -> OpIndex
    where
        ReduceFastApiCallContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphFastApiCallOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFastApiCallContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_find_ordered_hash_entry_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<FindOrderedHashEntryOp>,
    ) -> OpIndex
    where
        ReduceFindOrderedHashEntryContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphFindOrderedHashEntryOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFindOrderedHashEntryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float64_same_value_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Float64SameValueOp>,
    ) -> OpIndex
    where
        ReduceFloat64SameValueContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphFloat64SameValueOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloat64SameValueContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_binop_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<FloatBinopOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4Args<
                OpIndex,
                ReduceFloatBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloatBinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_is_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<FloatIsOp>,
    ) -> OpIndex
    where
        ReduceFloatIsContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphFloatIsOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloatIsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_unary_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<FloatUnaryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3Args<
                OpIndex,
                ReduceFloatUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFloatUnaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_constant_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<FrameConstantOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgs<
            ReduceFrameConstantContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFrameConstantContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<FrameStateOp>,
    ) -> OpIndex
    where
        UniformReducerAdapter<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphFrameStateWithOperation,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceFrameStateContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_binop_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<GenericBinopOp>,
    ) -> OpIndex
    where
        ReduceGenericBinopContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphGenericBinopOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGenericBinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_generic_unop_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<GenericUnopOp>,
    ) -> OpIndex
    where
        ReduceGenericUnopContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphGenericUnopOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGenericUnopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<GetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex
    where
        ReduceGetContinuationPreservedEmbedderDataContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphGetContinuationPreservedEmbedderDataOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGetContinuationPreservedEmbedderDataContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_get_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<GlobalGetOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsWasmGlobal<
                OpIndex,
                ReduceGlobalGetContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGlobalGetContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_set_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<GlobalSetOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexWasmGlobal<
                OpIndex,
                OpIndex,
                ReduceGlobalSetContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceGlobalSetContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_null_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<IsNullOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsValueType<
                OpIndex,
                ReduceIsNullContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceIsNullContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_root_constant_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<IsRootConstantOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsRootIndex<
                OpIndex,
                ReduceIsRootConstantContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceIsRootConstantContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_js_stack_check_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<JSStackCheckOp>,
    ) -> OpIndex
    where
        ReduceJSStackCheckContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphJsStackCheckOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceJSStackCheckContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_data_view_element_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadDataViewElementOp>,
    ) -> OpIndex
    where
        ReduceLoadDataViewElementContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphLoadDataViewElementOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadDataViewElementContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_dictionary_field_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadDictionaryFieldOp>,
    ) -> OpIndex
    where
        ReduceLoadDictionaryFieldContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphLoadDictionaryFieldOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadDictionaryFieldContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_external_pointer_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadExternalPointerOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsExternalPointerTagRange<
                OpIndex,
                CppHeapPointerTagRange,
                ReduceLoadExternalPointerContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadExternalPointerContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_field_by_index_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadFieldByIndexOp>,
    ) -> OpIndex
    where
        ReduceLoadFieldByIndexContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphLoadFieldByIndexOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadFieldByIndexContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_message_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadMessageOp>,
    ) -> OpIndex
    where
        ReduceLoadMessageContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphLoadMessageOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadMessageContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadOp>,
    ) -> OpIndex
    where
        GraphEmitter<StackBottom<U, V>>: ReduceInputGraphLoad,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadRootRegisterOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation<
            ReduceLoadRootRegisterContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadRootRegisterContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_argument_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadStackArgumentOp>,
    ) -> OpIndex
    where
        ReduceLoadStackArgumentContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphLoadStackArgumentOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadStackArgumentContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_pointer_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadStackPointerOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation_3<
            ReduceLoadStackPointerContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadStackPointerContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_trusted_pointer_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadTrustedPointerOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5ArgsOpIndexLoadOpKind<
                OpIndex,
                OpIndex,
                ReduceLoadTrustedPointerContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadTrustedPointerContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_typed_element_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<LoadTypedElementOp>,
    ) -> OpIndex
    where
        ReduceLoadTypedElementContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphLoadTypedElementOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceLoadTypedElementContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<MajorGCForCompilerTestingOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation_9<
            ReduceMajorGCForCompilerTestingContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMajorGCForCompilerTestingContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<MakeTupleOp>,
    ) -> OpIndex
    where
        GraphVisitor<W>: Asm<U>,
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsAny<
                OpIndex,
                ReduceMakeTupleContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
                Vector<OpIndex>,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMakeTupleContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_maybe_grow_fast_elements_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<MaybeGrowFastElementsOp>,
    ) -> OpIndex
    where
        ReduceMaybeGrowFastElementsContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphMaybeGrowFastElementsOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMaybeGrowFastElementsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_barrier_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<MemoryBarrierOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsAtomicMemoryOrder<
            ReduceMemoryBarrierContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMemoryBarrierContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_copy_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<MemoryCopyOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndex_3<
            ReduceMemoryCopyContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMemoryCopyContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_fill_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<MemoryFillOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndex_2<
            ReduceMemoryFillContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceMemoryFillContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_arguments_elements_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<NewArgumentsElementsOp>,
    ) -> OpIndex
    where
        ReduceNewArgumentsElementsContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphNewArgumentsElementsOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNewArgumentsElementsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_array_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<NewArrayOp>,
    ) -> OpIndex
    where
        ReduceNewArrayContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphNewArrayOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNewArrayContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_cons_string_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<NewConsStringOp>,
    ) -> OpIndex
    where
        ReduceNewConsStringContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphNewConsStringOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNewConsStringContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_null_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<NullOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsValueType<
            ReduceNullContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceNullContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_numeric_value_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ObjectIsNumericValueOp>,
    ) -> OpIndex
    where
        ReduceObjectIsNumericValueContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphObjectIsNumericValueOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceObjectIsNumericValueContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ObjectIsOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsObjectIsOpKind<
                OpIndex,
                ReduceObjectIsContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceObjectIsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_osr_value_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<OsrValueOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsI32<
            ReduceOsrValueContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceOsrValueContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_binop_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<OverflowCheckedBinopOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsOverflowCheckedBinopOpKind<
                OpIndex,
                ReduceOverflowCheckedBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceOverflowCheckedBinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_unary_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<OverflowCheckedUnaryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOverflowCheckedUnaryOpKind<
                OpIndex,
                ReduceOverflowCheckedUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceOverflowCheckedUnaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ParameterOp>,
    ) -> OpIndex
    where
        GraphVisitor<W>: Asm<U>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableParameter,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceParameterContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pause_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<PauseOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation_5<
            ReducePauseContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePauseContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pending_loop_phi_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<PendingLoopPhiOp>,
    ) -> OpIndex {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePendingLoopPhiContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_phi_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<PhiOp>,
    ) -> OpIndex
    where
        GraphVisitor<W>: ResolvePhi + Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePhiContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_prepare_for_loop_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<PrepareForLoopOp>,
    ) -> OpIndex
    where
        ReducePrepareForLoopContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraph<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReducePrepareForLoopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_process_wasm_argument_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ProcessWasmArgumentOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2Args_2<
                OpIndex,
                OpIndex,
                ReduceProcessWasmArgumentContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceProcessWasmArgumentContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_projection_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ProjectionOp>,
    ) -> OpIndex
    where
        AssembleOutputGraphToNumberOrNumericClosure<GraphVisitor<W>, VariableReducer<W>, U>: CallWith3Args,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceProjectionContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_retain_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<RetainOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsOpIndex<
                OpIndex,
                ReduceRetainContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRetainContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_return_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ReturnOp>,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsVector<
                OpIndex,
                ReduceReturnContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceReturnContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_root_constant_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<RootConstantOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsRootIndex<
            ReduceRootConstantContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRootConstantContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<RttCanonOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsModuleTypeIndex<
                OpIndex,
                ReduceRttCanonContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRttCanonContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_runtime_abort_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<RuntimeAbortOp>,
    ) -> OpIndex
    where
        ReduceRuntimeAbortContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphRuntimeAbortOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceRuntimeAbortContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_same_value_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<SameValueOp>,
    ) -> OpIndex
    where
        ReduceSameValueContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphSameValueOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSameValueContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<SelectOp>,
    ) -> OpIndex
    where
        DuplicationOptimizationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        >: ReduceInputGraphSelect,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSelectContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast()))
            .reduce_input_graph::<U, V>(ig_index, op)
            .base
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_continuation_preserved_embedder_data_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<SetContinuationPreservedEmbedderDataOp>,
    ) -> OpIndex
    where
        ReduceSetContinuationPreservedEmbedderDataContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphSetContinuationPreservedEmbedderDataOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSetContinuationPreservedEmbedderDataContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_stack_pointer_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<SetStackPointerOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsOpIndex_2<
                OpIndex,
                ReduceSetStackPointerContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSetStackPointerContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_shift_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ShiftOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsShiftOpKind<
                OpIndex,
                OpIndex,
                ReduceShiftContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceShiftContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_binop_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128BinopOp>,
    ) -> OpIndex
    where
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >: ReduceSimd128BinopWithLeft,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128BinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast()))
            .reduce_input_graph_simd128_binop_op::<U, V, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_constant_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ConstantOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsStr<
                array<u8, 16>,
                ReduceSimd128ConstantContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ConstantContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_extract_lane_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ExtractLaneOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsSimd128ExtractLaneOpKind<
                OpIndex,
                ReduceSimd128ExtractLaneContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ExtractLaneContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_lane_memory_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128LaneMemoryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith8Args<
                OpIndex,
                OpIndex,
                ReduceSimd128LaneMemoryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128LaneMemoryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_pair_deinterleave_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128LoadPairDeinterleaveOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsLoadOpKind<
            ReduceSimd128LoadPairDeinterleaveContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128LoadPairDeinterleaveContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128LoadTransformOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
                OpIndex,
                ReduceSimd128LoadTransformContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128LoadTransformContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128MoveLaneOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
            ReduceSimd128MoveLaneContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128MoveLaneContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_reduce_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ReduceOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsSimd128ReduceOpKind<
            ReduceSimd128ReduceContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ReduceContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_replace_lane_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ReplaceLaneOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsSimd128ReplaceLaneOpKind<
                OpIndex,
                OpIndex,
                ReduceSimd128ReplaceLaneContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ReplaceLaneContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shift_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ShiftOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind<
                OpIndex,
                OpIndex,
                ReduceSimd128ShiftContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ShiftContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shuffle_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128ShuffleOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsSimd128ShuffleOpKind<
                OpIndex,
                array<u8, 16>,
                ReduceSimd128ShuffleContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128ShuffleContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_splat_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128SplatOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsSimd128SplatOpKind<
                OpIndex,
                ReduceSimd128SplatContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128SplatContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_ternary_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128TernaryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsOpIndex<
                OpIndex,
                ReduceSimd128TernaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128TernaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_test_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128TestOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsSimd128TestOpKind<
                OpIndex,
                ReduceSimd128TestContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128TestContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_unary_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd128UnaryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsSimd128UnaryOpKind<
                OpIndex,
                ReduceSimd128UnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd128UnaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_binop_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256BinopOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexSimd256BinopOpKind<
                OpIndex,
                ReduceSimd256BinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256BinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_constant_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ConstantOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsStr_3<
                array<u8, 32>,
                ReduceSimd256ConstantContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ConstantContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_extract128_lane_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256Extract128LaneOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsU8<
                OpIndex,
                ReduceSimd256Extract128LaneContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256Extract128LaneContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256LoadTransformOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
                OpIndex,
                ReduceSimd256LoadTransformContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256LoadTransformContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_permq_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256PermqOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsU8_2<
                OpIndex,
                ReduceSimd256PermqContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256PermqContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shift_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ShiftOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexSimd256ShiftOpKind<
                OpIndex,
                OpIndex,
                ReduceSimd256ShiftContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ShiftContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufd_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ShufdOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsU8_3<
                OpIndex,
                ReduceSimd256ShufdContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ShufdContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufps_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256ShufpsOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexU8<
                OpIndex,
                ReduceSimd256ShufpsContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256ShufpsContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_splat_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256SplatOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsSimd256SplatOpKind<
            ReduceSimd256SplatContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256SplatContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_ternary_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256TernaryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsOpIndexSimd256TernaryOpKind<
                OpIndex,
                ReduceSimd256TernaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256TernaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unary_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256UnaryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsSimd256UnaryOpKind<
                OpIndex,
                ReduceSimd256UnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256UnaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unpack_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Simd256UnpackOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexSimd256UnpackOpKind<
                OpIndex,
                ReduceSimd256UnpackContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimd256UnpackContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd_pack128_to256_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<SimdPack128To256Op>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2Args_3<
                OpIndex,
                ReduceSimdPack128To256Continuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSimdPack128To256Continuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_pointer_greater_than_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StackPointerGreaterThanOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsStackCheckKind<
                OpIndex,
                ReduceStackPointerGreaterThanContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStackPointerGreaterThanContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_slot_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StackSlotOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsI32<
            ReduceStackSlotContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStackSlotContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_static_assert_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StaticAssertOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsStr<
                OpIndex,
                ReduceStaticAssertContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStaticAssertContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_data_view_element_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreDataViewElementOp>,
    ) -> OpIndex
    where
        ReduceStoreDataViewElementContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStoreDataViewElementOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreDataViewElementContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_message_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreMessageOp>,
    ) -> OpIndex
    where
        ReduceStoreMessageContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStoreMessageOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreMessageContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_typed_element_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StoreTypedElementOp>,
    ) -> OpIndex
    where
        ReduceStoreTypedElementContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStoreTypedElementOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStoreTypedElementContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_as_wtf16_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringAsWtf16Op>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWithArgsOpIndex_4<
                OpIndex,
                ReduceStringAsWtf16Continuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringAsWtf16Continuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_at_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringAtOp>,
    ) -> OpIndex
    where
        ReduceStringAtContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringAtOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringAtContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_comparison_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringComparisonOp>,
    ) -> OpIndex
    where
        ReduceStringComparisonContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringComparisonOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringComparisonContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_concat_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringConcatOp>,
    ) -> OpIndex
    where
        ReduceStringConcatContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringConcatOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringConcatContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_from_code_point_at_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringFromCodePointAtOp>,
    ) -> OpIndex
    where
        ReduceStringFromCodePointAtContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringFromCodePointAtOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringFromCodePointAtContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_index_of_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringIndexOfOp>,
    ) -> OpIndex
    where
        ReduceStringIndexOfContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringIndexOfOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringIndexOfContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_length_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringLengthOp>,
    ) -> OpIndex
    where
        ReduceStringLengthContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringLengthOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringLengthContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_locale_compare_intl_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringLocaleCompareIntlOp>,
    ) -> OpIndex
    where
        ReduceStringLocaleCompareIntlContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringLocaleCompareIntlOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringLocaleCompareIntlContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_or_oddball_strict_equal_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringOrOddballStrictEqualOp>,
    ) -> OpIndex
    where
        ReduceStringOrOddballStrictEqualContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringOrOddballStrictEqualOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringOrOddballStrictEqualContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_prepare_for_get_code_unit_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringPrepareForGetCodeUnitOp>,
    ) -> OpIndex
    where
        ReduceStringPrepareForGetCodeUnitContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringPrepareForGetCodeUnitOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringPrepareForGetCodeUnitContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_slice_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringSliceOp>,
    ) -> OpIndex
    where
        ReduceStringSliceContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringSliceOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringSliceContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_substring_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringSubstringOp>,
    ) -> OpIndex
    where
        ReduceStringSubstringContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringSubstringOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringSubstringContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_to_case_intl_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StringToCaseIntlOp>,
    ) -> OpIndex
    where
        ReduceStringToCaseIntlContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphStringToCaseIntlOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStringToCaseIntlContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_atomic_rmw_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StructAtomicRMWOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith9ArgsOptionalOpIndex<
                OpIndex,
                OpIndex,
                OptionalOpIndex,
                ReduceStructAtomicRMWContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStructAtomicRMWContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_get_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StructGetOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith8ArgsOptionalOpIndexOptionalOpIndex<
                OpIndex,
                OptionalOpIndex,
                ReduceStructGetContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStructGetContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_set_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<StructSetOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith10Args<
                OpIndex,
                OpIndex,
                OptionalOpIndex,
                ReduceStructSetContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceStructSetContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_switch_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<SwitchOp>,
    ) -> OpIndex
    where
        GraphVisitor<W>: AssembleOutputGraphSwitch,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceSwitchContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, W>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TaggedBitcastOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsRegisterRepresentation<
                OpIndex,
                ReduceTaggedBitcastContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTaggedBitcastContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tail_call_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TailCallOp>,
    ) -> OpIndex
    where
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexVector<
                OpIndex,
                ReduceTailCallContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTailCallContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_to_number_or_numeric_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<ToNumberOrNumericOp>,
    ) -> OpIndex
    where
        ReduceToNumberOrNumericContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphToNumberOrNumericOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceToNumberOrNumericContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_and_store_array_element_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TransitionAndStoreArrayElementOp>,
    ) -> OpIndex
    where
        ReduceTransitionAndStoreArrayElementContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphTransitionAndStoreArrayElementOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTransitionAndStoreArrayElementContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TransitionElementsKindOp>,
    ) -> OpIndex
    where
        ReduceTransitionElementsKindContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphTransitionElementsKindOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTransitionElementsKindContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_or_check_map_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TransitionElementsKindOrCheckMapOp>,
    ) -> OpIndex
    where
        ReduceTransitionElementsKindOrCheckMapContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphTransitionElementsKindOrCheckMapOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTransitionElementsKindOrCheckMapContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_untagged_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TruncateJSPrimitiveToUntaggedOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsUntaggedKind<
                OpIndex,
                ReduceTruncateJSPrimitiveToUntaggedContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTruncateJSPrimitiveToUntaggedContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TruncateJSPrimitiveToWord32OrDeoptOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsJsPrimitiveKind<
                OpIndex,
                OpIndex,
                ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_try_change_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TryChangeOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4ArgsTryChangeOpKind<
                OpIndex,
                ReduceTryChangeContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTryChangeContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_typed_array_length_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<TypedArrayLengthOp>,
    ) -> OpIndex
    where
        ReduceTypedArrayLengthContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphTypedArrayLengthOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceTypedArrayLengthContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_unreachable_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<UnreachableOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation_2<
            ReduceUnreachableContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceUnreachableContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_array_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmAllocateArrayOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexArrayType<
                OpIndex,
                OpIndex,
                ReduceWasmAllocateArrayContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmAllocateArrayContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_struct_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmAllocateStructOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsStructType<
                OpIndex,
                ReduceWasmAllocateStructContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmAllocateStructContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_fx_arg_buffer_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmFXArgBufferOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperation_6<
            ReduceWasmFXArgBufferContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmFXArgBufferContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_inc_coverage_counter_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmIncCoverageCounterOp>,
    ) -> OpIndex
    where
        ReduceWasmIncCoverageCounterContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphWasmIncCoverageCounterOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmIncCoverageCounterContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_ref_func_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmRefFuncOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsU32<
                OpIndex,
                ReduceWasmRefFuncContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmRefFuncContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_stack_check_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmStackCheckOp>,
    ) -> OpIndex
    where
        ReduceWasmStackCheckContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphWasmStackCheckOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmStackCheckContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_op_index::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_trap_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmTrapOp>,
    ) -> OpIndex
    where
        ReduceWasmTrapContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphWasmTrapOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTrapContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_annotation_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmTypeAnnotationOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith2ArgsByteArray<
                OpIndex,
                ReduceWasmTypeAnnotationContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTypeAnnotationContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_cast_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmTypeCastOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith4Args2OptionalOpIndexes<
                OpIndex,
                OptionalOpIndex,
                OptionalOpIndex,
                ReduceWasmTypeCastContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTypeCastContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_check_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WasmTypeCheckOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOptionalOpIndexWasmTypeCheckConfig<
                OpIndex,
                OptionalOpIndex,
                ReduceWasmTypeCheckContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
        GraphVisitor<W>: Asm<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWasmTypeCheckContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_weak_collection_get_op<U: Copy, V: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WeakCollectionGetOp>,
    ) -> OpIndex
    where
        ReduceWeakCollectionGetContinuation<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceInputGraphWeakCollectionGetOp<(), ()>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWeakCollectionGetContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph_2::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word32_pair_binop_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word32PairBinopOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind<
                OpIndex,
                ReduceWord32PairBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord32PairBinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word64Add3Op>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndex<
                OpIndex,
                ReduceWord64Add3Continuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord64Add3Continuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word64AddSub128BinopOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith5ArgsOpIndex<
                OpIndex,
                ReduceWord64AddSub128BinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord64AddSub128BinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_mul_wide_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<Word64MulWideOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsOpIndexWord64MulWideOpKind<
                OpIndex,
                ReduceWord64MulWideContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWord64MulWideContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_deopt_on_overflow_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WordBinopDeoptOnOverflowOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith7ArgsOpIndex<
                OpIndex,
                OpIndex,
                ReduceWordBinopDeoptOnOverflowContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWordBinopDeoptOnOverflowContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WordBinopOp>,
    ) -> OpIndex
    where
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >: ReduceWordBinopWithLeft,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWordBinopContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_unary_op<U: Copy, V: Copy, W: Copy>(
        &self,
        ig_index: OpIndex,
        op: Ptr<WordUnaryOp>,
    ) -> OpIndex
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: ReduceOperationWith3ArgsWordUnaryOpKind<
                OpIndex,
                ReduceWordUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
        OutputGraphAssembler<GraphVisitor<W>, VariableReducer<W>>: Map + Assembler<U>,
    {
        if matches!(*self.liveness.deref_mut().index_mut(ig_index), OperationStateLiveness::Dead) {
            return OpIndex::invalid();
        }
        Ptr::to(&mut ReduceWordUnaryContinuation::<StackCheckLoweringReducer<T>>::new(self.p().cast())).reduce_input_graph::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>, U, V, W, StackCheckLoweringReducer<T>, U, V>(ig_index, op)
    }

    #[inline]
    pub unsafe fn is_leaf_function(&self) -> bool { self.analyzer.is_leaf_function() }
}

rt::forward!(DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>> as ReduceInputGraphOperationWithOp<ReduceStoreContinuation<StackCheckLoweringReducer<GrowableStacksReducer>>>: reduce_input_graph_operation(&self, ig_index: OpIndex, op: Ptr<StoreOp>) -> OpIndex = Self::reduce_input_graph_operation_growable_stacks_reducer_store_op);
rt::forward!(DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>> as ReduceInputGraphOperationWithOpTrapIfOp<ReduceTrapIfContinuation<StackCheckLoweringReducer<GrowableStacksReducer>>>: reduce_input_graph_operation(&self, ig_index: OpIndex, op: Ptr<TrapIfOp>) -> OpIndex = Self::reduce_input_graph_operation_growable_stacks_reducer_trap_if_op);
rt::forward!(DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>> as ReduceInputGraphOperationWithOp<ReduceStoreContinuation<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>>: reduce_input_graph_operation(&self, ig_index: OpIndex, op: Ptr<StoreOp>) -> OpIndex = Self::reduce_input_graph_operation_dead_code_elimination_reducer_store_op);
rt::forward!(DeadCodeEliminationReducer<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>> as ReduceInputGraphOperationWithOpTrapIfOp<ReduceTrapIfContinuation<StackCheckLoweringReducer<StoreStoreEliminationReducer<WasmJSLoweringReducer>>>>: reduce_input_graph_operation(&self, ig_index: OpIndex, op: Ptr<TrapIfOp>) -> OpIndex = Self::reduce_input_graph_operation_dead_code_elimination_reducer_trap_if_op);
