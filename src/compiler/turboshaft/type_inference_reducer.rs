// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-inference-reducer.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::lib::algorithm::reverse;
use crate::lib::array::array;
use crate::lib::functional::{
    ConstructAvailableCollationsClosure, ConstructAvailableNumberingSystemsClosure,
    ConstructPrintTurboshaftGraphForTurbolizerClosure, __policy_func, __policy_func_4, __policy_storage, function_3,
    function_5, function_8,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::type_traits::{CallWithSeed, CallWithStream};
use crate::src::base::contextual::ContextualVariable;
use crate::src::base::flags::CheckMapsFlags;
use crate::src::base::logging::v8_fatal;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::template_meta_programming::list::List1;
use crate::src::base::vector::{ConstVector, Vector, vector_of};
use crate::src::baseline::baseline_compiler::Call;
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
    AssemblerAssertTypesReducer, AssemblerData, AssemblerOpInterfaceAssertTypesReducer,
    AssemblerOpInterfaceTypedOptimizationsReducer, AssemblerTypedOptimizationsReducer, EmitProjectionReducer,
    GraphEmitter, InputGraph, OutputGraph, OutputsRep, ReducePhi, ReducerBase, StackBottom,
};
use crate::src::compiler::turboshaft::assert_types_reducer::{AssertTypesReducer, New, ReduceInputGraph};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{Construct, Destroy, PhaseZone};
use crate::src::compiler::turboshaft::copying_phase::{
    Analyze, GraphZone, ModifiableInputGraph, ReduceGetContinuationPreservedEmbedderData,
    ReduceMajorGcForCompilerTesting,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph, PredecessorIterator};
use crate::src::compiler::turboshaft::index::{
    Any, BlockIndex, CallTarget, Float, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, V, Word, Word32,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::Bind;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOpKind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOpKind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp, AtomicRMWOpBinOp,
    AtomicWord32PairOp, AtomicWord32PairOpKind, BigIntBinopOp, BigIntBinopOpKind, BigIntComparisonOp,
    BigIntComparisonOpKind, BigIntUnaryOp, BigIntUnaryOpKind, BitcastWord32PairToFloat64Op, BranchOp,
    CatchBlockBeginOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ChangeOrDeoptOp, ChangeOrDeoptOpKind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMaglevTypeOp, CheckMapsOp, CheckTurboshaftTypeOfOp,
    CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind,
    ConstantOpStorage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOpInputAssumptions, ConvertJSPrimitiveToUntaggedOpUntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOpUntaggedKind, ConvertOp, ConvertOpKind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOpInputInterpretation, ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOpInputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp,
    DeoptimizeIfOp, DeoptimizeOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOpKind, EnsureWritableFastElementsOp,
    ExternConvertAnyOp, FastApiCallParameters, FindOrderedHashEntryOp, FindOrderedHashEntryOpKind, Float64SameValueOp,
    FloatBinopOp, FloatBinopOpKind, FloatIsOp, FloatUnaryOp, FloatUnaryOpKind, FrameConstantOp, FrameConstantOpKind,
    FrameStateOp, GenericBinopOpKind, GenericUnopOpKind, GetContinuationPreservedEmbedderDataOp, GlobalGetOp,
    GlobalSetOp, IsNullOp, IsRootConstantOp, JSStackCheckOp, JSStackCheckOpKind, LaneKind, LoadDataViewElementOp,
    LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOpKind, LoadRootRegisterOp,
    LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp,
    MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp,
    NewArrayOp, NewArrayOpKind, NewConsStringOp, NullOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOpInputAssumptions, ObjectIsOpKind, OpEffects, Operation, OperationT, OsrValueOp, OverflowCheckedBinopOp,
    OverflowCheckedBinopOpKind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOpKind, ParameterOp, PauseOp,
    PrepareForLoopOp, ProcessWasmArgumentOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp,
    SameValueOp, SameValueOpMode, SelectOp, SelectOpImplementation, SetContinuationPreservedEmbedderDataOp,
    SetStackPointerOp, ShiftOp, ShiftOpKind, Simd128BinopOp, Simd128BinopOpKind, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128ExtractLaneOpKind, Simd128LaneMemoryOp, Simd128LaneMemoryOpMode,
    Simd128LoadPairDeinterleaveOp, Simd128LoadPairDeinterleaveOpKind, Simd128LoadTransformOp,
    Simd128LoadTransformOpTransformKind, Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReduceOpKind, Simd128ReplaceLaneOp,
    Simd128ReplaceLaneOpKind, Simd128ShiftOp, Simd128ShiftOpKind, Simd128ShuffleOp, Simd128ShuffleOpKind,
    Simd128SplatOp, Simd128SplatOpKind, Simd128TernaryOp, Simd128TernaryOpKind, Simd128TestOp, Simd128TestOpKind,
    Simd128UnaryOp, Simd128UnaryOpKind, Simd256BinopOp, Simd256BinopOpKind, Simd256ConstantOp, Simd256Extract128LaneOp,
    Simd256LoadTransformOp, Simd256LoadTransformOpTransformKind, Simd256ShiftOp, Simd256ShiftOpKind, Simd256ShufdOp,
    Simd256ShufpsOp, Simd256SplatOp, Simd256SplatOpKind, Simd256TernaryOp, Simd256TernaryOpKind, Simd256UnaryOp,
    Simd256UnaryOpKind, Simd256UnpackOp, Simd256UnpackOpKind, SimdPack128To256Op, StackPointerGreaterThanOp,
    StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op,
    StringAtOp, StringAtOpKind, StringComparisonOp, StringComparisonOpKind, StringConcatOp, StringFromCodePointAtOp,
    StringIndexOfOp, StringLengthOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp, StringSliceOp,
    StringSubstringOp, StringToCaseIntlOpKind, StructAtomicRMWOp, StructGetOp, StructSetOp, StructSetOpKind, SwitchOp,
    SwitchOpCase, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOpKind, TailCallOp, TransitionAndStoreArrayElementOp,
    TransitionAndStoreArrayElementOpKind, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    TruncateJSPrimitiveToUntaggedOpUntaggedKind, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOpKind,
    TypedArrayLengthOp, UnreachableOp, WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp,
    WasmIncCoverageCounterOp, WasmRefFuncOp, WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp,
    WasmTypeCheckOp, WeakCollectionGetOp, Word32PairBinopOp, Word32PairBinopOpKind, Word64Add3Op,
    Word64AddSub128BinopOp, Word64AddSub128BinopOpKind, Word64MulWideOp, Word64MulWideOpKind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOp,
    WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{GrowingBlockSidetable, GrowingOpIndexSidetable, GrowingSidetable};
use crate::src::compiler::turboshaft::snapshot_table::{
    NoChangeCallback, NoKeyData, SnapshotTable, SnapshotTableKey, SnapshotTableSnapshot,
};
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::type_inference_analysis::TypeInferenceAnalysis;
use crate::src::compiler::turboshaft::typer::{BranchRefinements, Typer};
use crate::src::compiler::turboshaft::types::{TupleType, Type};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceAbortCSADcheckContinuation, ReduceAbortCsaDcheck, ReduceAllocate, ReduceAllocateContinuation,
    ReduceAnyConvertExtern, ReduceAnyConvertExternContinuation, ReduceArgumentsLength,
    ReduceArgumentsLengthContinuation, ReduceArrayAtomicRMWContinuation, ReduceArrayAtomicRmw, ReduceArrayGet,
    ReduceArrayGetContinuation, ReduceArrayLength, ReduceArrayLengthContinuation, ReduceArraySet,
    ReduceArraySetContinuation, ReduceAssertNotNull, ReduceAssertNotNullContinuation, ReduceAssumeMap,
    ReduceAssumeMapContinuation, ReduceAtomicRMWContinuation, ReduceAtomicRmw, ReduceAtomicWord32PairContinuation,
    ReduceAtomicWord32PairWithArgs, ReduceBigIntBinopContinuation, ReduceBigIntComparisonContinuation,
    ReduceBigIntUnaryContinuation, ReduceBigintBinop, ReduceBigintComparison, ReduceBigintUnary,
    ReduceBitcastWord32PairToFloat64, ReduceBitcastWord32PairToFloat64Continuation, ReduceBranchContinuation,
    ReduceCallContinuation, ReduceCatchBlockBeginContinuation, ReduceChange, ReduceChangeContinuation,
    ReduceChangeOrDeopt, ReduceChangeOrDeoptContinuation, ReduceCheckEqualsInternalizedString,
    ReduceCheckEqualsInternalizedStringContinuation, ReduceCheckHomomorphic, ReduceCheckHomomorphicContinuation,
    ReduceCheckMaglevType, ReduceCheckMaglevTypeContinuation, ReduceCheckMaps, ReduceCheckMapsContinuation,
    ReduceCheckTurboshaftTypeOfContinuation, ReduceCheckedClosure, ReduceCheckedClosureContinuation, ReduceComment,
    ReduceCommentContinuation, ReduceCompareMaps, ReduceCompareMapsContinuation, ReduceComparisonContinuation,
    ReduceConstantContinuation, ReduceConvert, ReduceConvertContinuation, ReduceConvertJSPrimitiveToObjectContinuation,
    ReduceConvertJSPrimitiveToUntaggedContinuation, ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    ReduceConvertJsPrimitiveToObject, ReduceConvertJsPrimitiveToUntagged, ReduceConvertJsPrimitiveToUntaggedOrDeopt,
    ReduceConvertUntaggedToJSPrimitiveContinuation, ReduceConvertUntaggedToJsPrimitive, ReduceConvertWordToSmiOrDeopt,
    ReduceConvertWordToSmiOrDeoptContinuation, ReduceDead, ReduceDeadContinuation, ReduceDebugBreak,
    ReduceDebugBreakContinuation, ReduceDebugPrint, ReduceDebugPrintContinuation, ReduceDeoptimize,
    ReduceDeoptimizeContinuation, ReduceDeoptimizeIf, ReduceDeoptimizeIfContinuation, ReduceDoubleArrayMinMax,
    ReduceDoubleArrayMinMaxContinuation, ReduceEnsureWritableFastElements,
    ReduceEnsureWritableFastElementsContinuation, ReduceExternConvertAny, ReduceExternConvertAnyContinuation,
    ReduceFastApiCallContinuation, ReduceFindOrderedHashEntry, ReduceFindOrderedHashEntryContinuation,
    ReduceFloat64SameValue, ReduceFloat64SameValueContinuation, ReduceFloatBinopContinuation, ReduceFloatIs,
    ReduceFloatIsContinuation, ReduceFloatUnary, ReduceFloatUnaryContinuation, ReduceFrameConstant,
    ReduceFrameConstantContinuation, ReduceFrameState, ReduceFrameStateContinuation, ReduceGenericBinopContinuation,
    ReduceGenericUnopContinuation, ReduceGetContinuationPreservedEmbedderDataContinuation, ReduceGlobalGet,
    ReduceGlobalGetContinuation, ReduceGlobalSet, ReduceGlobalSetContinuation, ReduceGotoContinuation,
    ReduceInputGraphOperation, ReduceIsNull, ReduceIsNullContinuation, ReduceIsRootConstant,
    ReduceIsRootConstantContinuation, ReduceJSStackCheckContinuation, ReduceJsStackCheckWithArgs,
    ReduceLoadContinuation, ReduceLoadDataViewElement, ReduceLoadDataViewElementContinuation,
    ReduceLoadDictionaryFieldContinuation, ReduceLoadExternalPointer, ReduceLoadExternalPointerContinuation,
    ReduceLoadFieldByIndex, ReduceLoadFieldByIndexContinuation, ReduceLoadMessage, ReduceLoadMessageContinuation,
    ReduceLoadRootRegister, ReduceLoadRootRegisterContinuation, ReduceLoadStackArgument,
    ReduceLoadStackArgumentContinuation, ReduceLoadStackPointer, ReduceLoadStackPointerContinuation,
    ReduceLoadTrustedPointer, ReduceLoadTrustedPointerContinuation, ReduceLoadTypedElement,
    ReduceLoadTypedElementContinuation, ReduceLoadWithArgs, ReduceMajorGCForCompilerTestingContinuation,
    ReduceMakeTuple, ReduceMakeTupleContinuation, ReduceMaybeGrowFastElements, ReduceMaybeGrowFastElementsContinuation,
    ReduceMemoryBarrier, ReduceMemoryBarrierContinuation, ReduceMemoryCopy, ReduceMemoryCopyContinuation,
    ReduceMemoryFill, ReduceMemoryFillContinuation, ReduceNewArgumentsElements, ReduceNewArgumentsElementsContinuation,
    ReduceNewArray, ReduceNewArrayContinuation, ReduceNewConsString, ReduceNewConsStringContinuation, ReduceNull,
    ReduceNullContinuation, ReduceObjectIs, ReduceObjectIsContinuation, ReduceObjectIsNumericValue,
    ReduceObjectIsNumericValueContinuation, ReduceOperation, ReduceOperationWith10Args, ReduceOperationWith11Args,
    ReduceOperationWith2ArgsArgumentsLengthOpKind, ReduceOperationWith2ArgsBigint, ReduceOperationWith2ArgsBlock,
    ReduceOperationWith2ArgsEagerFrameState, ReduceOperationWith2ArgsFixedArray, ReduceOperationWith2ArgsFloat64,
    ReduceOperationWith2ArgsHeapObject, ReduceOperationWith2ArgsJsWeakCollection, ReduceOperationWith2ArgsObject,
    ReduceOperationWith2ArgsObjectEagerFrameState, ReduceOperationWith2ArgsObjectNodeType,
    ReduceOperationWith2ArgsObjectWord32, ReduceOperationWith2ArgsOpIndex, ReduceOperationWith2ArgsOpIndexBool,
    ReduceOperationWith2ArgsOpIndexDoubleArrayMinMaxOpKind, ReduceOperationWith2ArgsOpIndexElementsKind,
    ReduceOperationWith2ArgsOpIndexElementsTransition, ReduceOperationWith2ArgsOpIndexFeedbackSource,
    ReduceOperationWith2ArgsOpIndexRootIndex, ReduceOperationWith2ArgsOpIndexSimd128ReduceOpKind,
    ReduceOperationWith2ArgsOpIndexSimd128SplatOpKind, ReduceOperationWith2ArgsOpIndexSimd128TestOpKind,
    ReduceOperationWith2ArgsOpIndexSimd128UnaryOpKind, ReduceOperationWith2ArgsOpIndexSimd256SplatOpKind,
    ReduceOperationWith2ArgsOpIndexSimd256UnaryOpKind, ReduceOperationWith2ArgsOpIndexStackCheckKind,
    ReduceOperationWith2ArgsOpIndexU32, ReduceOperationWith2ArgsOpIndexU8, ReduceOperationWith2ArgsOpIndexU8_2,
    ReduceOperationWith2ArgsOpIndexValueType, ReduceOperationWith2ArgsOpIndexValueType_2,
    ReduceOperationWith2ArgsOpIndexWasmGlobal, ReduceOperationWith2ArgsOpIndex_2, ReduceOperationWith2ArgsOpIndex_3,
    ReduceOperationWith2ArgsOpIndex_4, ReduceOperationWith2ArgsOptionalOpIndex, ReduceOperationWith2ArgsString,
    ReduceOperationWith2ArgsWord32, ReduceOperationWith2ArgsWord32OpIndex, ReduceOperationWith2ArgsWord32Str,
    ReduceOperationWith2ArgsWord64, ReduceOperationWith3Args, ReduceOperationWith3ArgsBigint,
    ReduceOperationWith3ArgsContext, ReduceOperationWith3ArgsI32, ReduceOperationWith3ArgsI32RegisterRepresentation,
    ReduceOperationWith3ArgsJsPrimitive, ReduceOperationWith3ArgsJsPrimitive_2, ReduceOperationWith3ArgsNumericKind,
    ReduceOperationWith3ArgsObject, ReduceOperationWith3ArgsObjectConvertOpKind,
    ReduceOperationWith3ArgsObjectObjectIsOpKind, ReduceOperationWith3ArgsOpIndex,
    ReduceOperationWith3ArgsOpIndexArrayType, ReduceOperationWith3ArgsOpIndexFeedbackCell,
    ReduceOperationWith3ArgsOpIndexNumericKind, ReduceOperationWith3ArgsOpIndexOptionalOpIndex,
    ReduceOperationWith3ArgsOpIndexOptionalOpIndexRegisterRepresentation,
    ReduceOperationWith3ArgsOpIndexOptionalOpIndexWasmTypeCheckConfig,
    ReduceOperationWith3ArgsOpIndexOverflowCheckedUnaryOpKind, ReduceOperationWith3ArgsOpIndexSameValueOpMode,
    ReduceOperationWith3ArgsOpIndexSharedFlag, ReduceOperationWith3ArgsOpIndexSimd128BinopOpKind,
    ReduceOperationWith3ArgsOpIndexSimd128ExtractLaneOpKind, ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind,
    ReduceOperationWith3ArgsOpIndexSimd256BinopOpKind, ReduceOperationWith3ArgsOpIndexSimd256ShiftOpKind,
    ReduceOperationWith3ArgsOpIndexSimd256UnpackOpKind, ReduceOperationWith3ArgsOpIndexStructType,
    ReduceOperationWith3ArgsOpIndexU8, ReduceOperationWith3ArgsOpIndexVector,
    ReduceOperationWith3ArgsOpIndexVectorVector, ReduceOperationWith3ArgsOpIndexWasmGlobal,
    ReduceOperationWith3ArgsOpIndexWord64MulWideOpKind, ReduceOperationWith3ArgsOpIndex_2,
    ReduceOperationWith3ArgsOpIndex_3, ReduceOperationWith3ArgsOpIndex_4, ReduceOperationWith3ArgsSmi,
    ReduceOperationWith3ArgsSmiCreateArgumentsType, ReduceOperationWith3ArgsString,
    ReduceOperationWith3ArgsStringString, ReduceOperationWith3ArgsStringStringSmi,
    ReduceOperationWith3ArgsStringWord32, ReduceOperationWith3ArgsStringWord32_2, ReduceOperationWith3ArgsWord,
    ReduceOperationWith3ArgsWord32, ReduceOperationWith3ArgsWord64, ReduceOperationWith3ArgsWord64NewArrayOpKind,
    ReduceOperationWith4Args, ReduceOperationWith4ArgsBigint, ReduceOperationWith4ArgsHeapObject,
    ReduceOperationWith4ArgsJsPrimitive, ReduceOperationWith4ArgsOpIndex, ReduceOperationWith4ArgsOpIndexBlock,
    ReduceOperationWith4ArgsOpIndexOpIndex, ReduceOperationWith4ArgsOpIndexOpIndexLoadOpKind,
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndex, ReduceOperationWith4ArgsOpIndexOpIndexOpIndexConvertReceiverMode,
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndexSimd256TernaryOpKind,
    ReduceOperationWith4ArgsOpIndexOpIndexSimd128ShuffleOpKind, ReduceOperationWith4ArgsOpIndexOptionalOpIndex,
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexCheckForNull,
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexOptionalOpIndex,
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexValueType, ReduceOperationWith4ArgsWord32,
    ReduceOperationWith4ArgsWord32SwitchOpCase, ReduceOperationWith4ArgsWordWord32, ReduceOperationWith5Args,
    ReduceOperationWith5ArgsCallTarget, ReduceOperationWith5ArgsEagerFrameState,
    ReduceOperationWith5ArgsJsPrimitiveKind, ReduceOperationWith5ArgsObject,
    ReduceOperationWith5ArgsObjectLazyFrameState, ReduceOperationWith5ArgsObjectLazyFrameStateObjectConversion,
    ReduceOperationWith5ArgsOpIndex, ReduceOperationWith5ArgsOpIndexLoadOpKind,
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind, ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2,
    ReduceOperationWith5ArgsOpIndexObject, ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind,
    ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind, ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind,
    ReduceOperationWith5ArgsWord, ReduceOperationWith6Args, ReduceOperationWith6ArgsHeapObject,
    ReduceOperationWith6ArgsJsArray, ReduceOperationWith6ArgsLazyFrameState, ReduceOperationWith6ArgsObject,
    ReduceOperationWith6ArgsObjectObject, ReduceOperationWith6ArgsObjectWord64, ReduceOperationWith6ArgsOpIndex,
    ReduceOperationWith6ArgsOpIndexOpIndex, ReduceOperationWith7Args, ReduceOperationWith7ArgsHeapObject,
    ReduceOperationWith7ArgsJsFunction, ReduceOperationWith7ArgsObject, ReduceOperationWith7ArgsWord,
    ReduceOperationWith8Args, ReduceOperationWith8ArgsOptionalOpIndex, ReduceOperationWith8ArgsOptionalOpIndexOpIndex,
    ReduceOperationWith8ArgsOptionalOpIndexStructType, ReduceOperationWith8ArgsSimd128LaneMemoryOpMode,
    ReduceOperationWith9Args, ReduceOperationWith9ArgsJsReceiver, ReduceOperationWith9ArgsOptionalOpIndex,
    ReduceOperationWithArgs, ReduceOperationWithArgsAbortReason, ReduceOperationWithArgsAtomicMemoryOrder,
    ReduceOperationWithArgsFrameConstantOpKind, ReduceOperationWithArgsI32, ReduceOperationWithArgsJsStackCheckOpKind,
    ReduceOperationWithArgsObject, ReduceOperationWithArgsObject_2, ReduceOperationWithArgsOpIndex,
    ReduceOperationWithArgsOpIndex_2, ReduceOperationWithArgsOpIndex_3, ReduceOperationWithArgsOpIndex_4,
    ReduceOperationWithArgsRootIndex, ReduceOperationWithArgsStr, ReduceOperationWithArgsString,
    ReduceOperationWithArgsU8, ReduceOperationWithArgsU8_2, ReduceOperationWithArgsUsize,
    ReduceOperationWithArgsValueType, ReduceOperationWithArgsWord64, ReduceOperation_19, ReduceOperation_2,
    ReduceOperation_3, ReduceOperation_4, ReduceOperation_5, ReduceOperation_6, ReduceOperation_7, ReduceOperation_8,
    ReduceOperation_9, ReduceOsrValue, ReduceOsrValueContinuation, ReduceOverflowCheckedBinopContinuation,
    ReduceOverflowCheckedUnary, ReduceOverflowCheckedUnaryContinuation, ReduceParameter, ReduceParameterContinuation,
    ReducePause, ReducePauseContinuation, ReducePrepareForLoop, ReducePrepareForLoopContinuation,
    ReduceProcessWasmArgument, ReduceProcessWasmArgumentContinuation, ReduceRetain, ReduceRetainContinuation,
    ReduceReturn, ReduceReturnContinuation, ReduceRootConstant, ReduceRootConstantContinuation, ReduceRttCanon,
    ReduceRttCanonContinuation, ReduceRuntimeAbort, ReduceRuntimeAbortContinuation, ReduceSameValue,
    ReduceSameValueContinuation, ReduceSelect, ReduceSelectContinuation, ReduceSetContinuationPreservedEmbedderData,
    ReduceSetContinuationPreservedEmbedderDataContinuation, ReduceSetStackPointer, ReduceSetStackPointerContinuation,
    ReduceShift, ReduceShiftContinuation, ReduceSimd128Binop, ReduceSimd128BinopContinuation, ReduceSimd128Constant,
    ReduceSimd128ConstantContinuation, ReduceSimd128ExtractLane, ReduceSimd128ExtractLaneContinuation,
    ReduceSimd128LaneMemory, ReduceSimd128LaneMemoryContinuation, ReduceSimd128LoadPairDeinterleave,
    ReduceSimd128LoadPairDeinterleaveContinuation, ReduceSimd128LoadTransform, ReduceSimd128LoadTransformContinuation,
    ReduceSimd128MoveLane, ReduceSimd128MoveLaneContinuation, ReduceSimd128Reduce, ReduceSimd128ReduceContinuation,
    ReduceSimd128ReplaceLane, ReduceSimd128ReplaceLaneContinuation, ReduceSimd128Shift, ReduceSimd128ShiftContinuation,
    ReduceSimd128Shuffle, ReduceSimd128ShuffleContinuation, ReduceSimd128Splat, ReduceSimd128SplatContinuation,
    ReduceSimd128Ternary, ReduceSimd128TernaryContinuation, ReduceSimd128Test, ReduceSimd128TestContinuation,
    ReduceSimd128Unary, ReduceSimd128UnaryContinuation, ReduceSimd256Binop, ReduceSimd256BinopContinuation,
    ReduceSimd256Constant, ReduceSimd256ConstantContinuation, ReduceSimd256Extract128Lane,
    ReduceSimd256Extract128LaneContinuation, ReduceSimd256LoadTransform, ReduceSimd256LoadTransformContinuation,
    ReduceSimd256Shift, ReduceSimd256ShiftContinuation, ReduceSimd256Shufd, ReduceSimd256ShufdContinuation,
    ReduceSimd256Shufps, ReduceSimd256ShufpsContinuation, ReduceSimd256Splat, ReduceSimd256SplatContinuation,
    ReduceSimd256Ternary, ReduceSimd256TernaryContinuation, ReduceSimd256Unary, ReduceSimd256UnaryContinuation,
    ReduceSimd256Unpack, ReduceSimd256UnpackContinuation, ReduceSimdPack128To256, ReduceSimdPack128To256Continuation,
    ReduceStackPointerGreaterThan, ReduceStackPointerGreaterThanContinuation, ReduceStackSlot,
    ReduceStackSlotContinuation, ReduceStaticAssert, ReduceStaticAssertContinuation, ReduceStoreContinuation,
    ReduceStoreDataViewElement, ReduceStoreDataViewElementContinuation, ReduceStoreMessage,
    ReduceStoreMessageContinuation, ReduceStoreTypedElement, ReduceStoreTypedElementContinuation, ReduceStoreWithArgs,
    ReduceStringAsWtf16, ReduceStringAsWtf16Continuation, ReduceStringAt, ReduceStringAtContinuation,
    ReduceStringComparison, ReduceStringComparisonContinuation, ReduceStringConcat, ReduceStringConcatContinuation,
    ReduceStringFromCodePointAt, ReduceStringFromCodePointAtContinuation, ReduceStringIndexOf,
    ReduceStringIndexOfContinuation, ReduceStringLength, ReduceStringLengthContinuation,
    ReduceStringLocaleCompareIntlContinuation, ReduceStringOrOddballStrictEqual,
    ReduceStringOrOddballStrictEqualContinuation, ReduceStringPrepareForGetCodeUnit,
    ReduceStringPrepareForGetCodeUnitContinuation, ReduceStringSlice, ReduceStringSliceContinuation,
    ReduceStringSubstring, ReduceStringSubstringContinuation, ReduceStringToCaseIntlContinuation,
    ReduceStructAtomicRMWContinuation, ReduceStructAtomicRmw, ReduceStructGet, ReduceStructGetContinuation,
    ReduceStructSet, ReduceStructSetContinuation, ReduceSwitchContinuation, ReduceTaggedBitcast,
    ReduceTaggedBitcastContinuation, ReduceTailCall, ReduceTailCallContinuation, ReduceToNumberOrNumericContinuation,
    ReduceTransitionAndStoreArrayElement, ReduceTransitionAndStoreArrayElementContinuation,
    ReduceTransitionElementsKind, ReduceTransitionElementsKindContinuation, ReduceTransitionElementsKindOrCheckMap,
    ReduceTransitionElementsKindOrCheckMapContinuation, ReduceTrapIf, ReduceTrapIfContinuation,
    ReduceTruncateJSPrimitiveToUntaggedContinuation, ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    ReduceTruncateJsPrimitiveToUntagged, ReduceTruncateJsPrimitiveToWord32OrDeopt, ReduceTryChange,
    ReduceTryChangeContinuation, ReduceTypedArrayLength, ReduceTypedArrayLengthContinuation, ReduceUnreachable,
    ReduceUnreachableContinuation, ReduceWasmAllocateArray, ReduceWasmAllocateArrayContinuation,
    ReduceWasmAllocateStruct, ReduceWasmAllocateStructContinuation, ReduceWasmFXArgBufferContinuation,
    ReduceWasmFxArgBuffer, ReduceWasmIncCoverageCounter, ReduceWasmIncCoverageCounterContinuation, ReduceWasmRefFunc,
    ReduceWasmRefFuncContinuation, ReduceWasmStackCheckContinuation, ReduceWasmStackCheckWithArgs, ReduceWasmTrap,
    ReduceWasmTrapContinuation, ReduceWasmTypeAnnotation, ReduceWasmTypeAnnotationContinuation, ReduceWasmTypeCast,
    ReduceWasmTypeCastContinuation, ReduceWasmTypeCheck, ReduceWasmTypeCheckContinuation, ReduceWeakCollectionGet,
    ReduceWeakCollectionGetContinuation, ReduceWord32PairBinop, ReduceWord32PairBinopContinuation, ReduceWord64Add3,
    ReduceWord64Add3Continuation, ReduceWord64AddSub128Binop, ReduceWord64AddSub128BinopContinuation,
    ReduceWord64MulWide, ReduceWord64MulWideContinuation, ReduceWordBinopContinuation, ReduceWordBinopDeoptOnOverflow,
    ReduceWordBinopDeoptOnOverflowContinuation, ReduceWordUnary, ReduceWordUnaryContinuation, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{ReducePendingLoopPhi, RemoveLast, ValueNumberingReducer};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::small_vector::INLINE_SIZE_4;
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
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::operations::GotoOp;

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
    pub op_to_key_mapping: GrowingOpIndexSidetable<optional<SnapshotTableKey<Type, NoKeyData>>>,
    pub block_to_snapshot_mapping: GrowingBlockSidetable<optional<SnapshotTableSnapshot<Type>>>,
    /// {predecessors} is used during merging, but we use an instance variable for
    /// it, in order to save memory and not reallocate it for each merge.
    pub predecessors: ZoneVector<SnapshotTableSnapshot<Type>>,
    pub analyzer: TypeInferenceAnalysis,
}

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
        Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
        T: GraphZone + InputGraph + OutputGraph + PhaseZone + ModifiableInputGraph,
        Self: Asm<T>,
    {
        UniformReducerAdapter::<Next>::construct::<(), (), (), (), (), (), ()>(
            this as *mut UniformReducerAdapter<Next>,
        );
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
        (*this).op_to_key_mapping = GrowingOpIndexSidetable::<optional<SnapshotTableKey<Type, NoKeyData>>>::new(
            <T as PhaseZone>::phase_zone(<Self as Asm<T>>::asm(this)),
            <T as OutputGraph>::output_graph(<Self as Asm<T>>::asm(this)),
        );
        (*this).block_to_snapshot_mapping = GrowingBlockSidetable::<optional<SnapshotTableSnapshot<Type>>>::with_size(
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
        __policy_func_4: ConstructPrintTurboshaftGraphForTurbolizerClosure<AnalyzeClosure<Next>>,
    {
        if matches!((*this).args.input_graph_typing, InputGraphTyping::Precise) {
            {
                let mut t = rt::room!(GrowingOpIndexSidetable<Type>);
                TypeInferenceAnalysis::run(&raw mut t, &raw mut (*this).analyzer);
                GrowingOpIndexSidetable::<Type>::assign_move(&raw mut (*this).input_graph_types, &raw mut t);
            }
            {
                rt::temp!(t, function_8<*mut ostream, *const Graph, *mut OpIndex>);
                Tracing::print_per_operation_data(
                    ContextualVariable::<Tracing, Tracing>::get(),
                    c"Types".as_ptr(),
                    <T as InputGraph>::input_graph(<Self as Asm<T>>::asm(this)),
                    {
                        <function_8<*mut ostream, *const Graph, *mut OpIndex>>::construct::<AnalyzeClosure<Next>>(
                            t.p(),
                            AnalyzeClosure::<Next> { this_: this },
                        );
                        t.live()
                    },
                );
            }
        }
    }

    #[inline]
    pub unsafe fn get_input_graph_type(this: *mut Self, ig_index: OpIndex) -> Type {
        *GrowingOpIndexSidetable::<Type>::index_mut(&raw mut (*this).input_graph_types, ig_index)
    }

    #[inline]
    pub unsafe fn reduce_operation_abort_csa_dcheck<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceAbortCsaDcheck<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceAbortCSADcheckContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_allocate<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex
    where
        T: ReduceAllocate<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceAllocateContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_any_convert_extern<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceAnyConvertExtern<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceAnyConvertExternContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_arguments_length<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: ArgumentsLengthOpKind,
        args_2: i32,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceArgumentsLength<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceArgumentsLengthContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_array_atomic_rmw<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOpBinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceArrayAtomicRmw<OpIndex, OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceArrayAtomicRMWContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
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
    pub unsafe fn reduce_operation_array_get<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional<u8>,
        args_6: SharedFlag,
    ) -> OpIndex
    where
        T: ReduceArrayGet<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceArrayGetContinuation::<Next>::new(this as *mut Next)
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
        args_4: SharedFlag,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceArrayLength<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceArrayLengthContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_array_set<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional<u8>,
        args_7: WriteBarrierKind,
        args_8: ArraySetOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceArraySet<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceArraySetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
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
    pub unsafe fn reduce_operation_assert_not_null<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceAssertNotNull<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceAssertNotNullContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_assume_map<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: ReduceAssumeMap<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceAssumeMapContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_atomic_rmw<T: Copy, U: Copy, V: Copy, W: Copy>(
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceAtomicRMWContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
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
    pub unsafe fn reduce_operation_atomic_word32_pair<T: Copy, U: Copy, V: Copy, W: Copy>(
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceAtomicWord32PairWithArgs<
                OpIndex,
                OptionalOpIndex,
                OptionalOpIndex,
                V,
                (),
                (),
                (),
                (),
                (),
                W,
                (),
                (),
                (),
                (),
            >,
    {
        let index = ReduceAtomicWord32PairContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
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
    pub unsafe fn reduce_operation_bigint_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceBigintBinop<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceBigIntBinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_bigint_comparison<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceBigintComparison<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceBigIntComparisonContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_bigint_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: BigIntUnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceBigintUnary<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceBigIntUnaryContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_bitcast_word32_pair_to_float64<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceBitcastWord32PairToFloat64<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceBitcastWord32PairToFloat64Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
        T: ReduceChange<Ts0, Ts3, Ts3, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceChangeContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, Ts3, Ts3, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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
        T: ReduceChangeOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceChangeOrDeoptContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceCheckEqualsInternalizedString<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceCheckEqualsInternalizedStringContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceCheckHomomorphic<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceCheckHomomorphicContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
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
    pub unsafe fn reduce_operation_check_maglev_type<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NodeType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceCheckMaglevType<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceCheckMaglevTypeContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_check_maps<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceCheckMaps<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceCheckMapsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(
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
    pub unsafe fn reduce_operation_checked_closure<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceCheckedClosure<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceCheckedClosureContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_comment<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: *const i8) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceComment<V, (), (), (), (), (), (), ()>,
    {
        let index =
            ReduceCommentContinuation::<Next>::new(this as *mut Next).reduce::<U, V, (), (), (), (), (), (), ()>(args);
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
    pub unsafe fn reduce_operation_compare_maps<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceCompareMaps<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceCompareMapsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_convert<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertOpKind,
        args_3: ConvertOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceConvert<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceConvertContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_convert_js_primitive_to_object<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceConvertJsPrimitiveToObject<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceConvertJSPrimitiveToObjectContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_convert_js_primitive_to_untagged<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceConvertJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceConvertJSPrimitiveToUntaggedContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceConvertJsPrimitiveToUntaggedOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_convert_untagged_to_js_primitive<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOpJSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOpInputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceConvertUntaggedToJsPrimitive<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceConvertUntaggedToJSPrimitiveContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_convert_word_to_smi_or_deopt<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOpInputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceConvertWordToSmiOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceConvertWordToSmiOrDeoptContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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
    pub unsafe fn reduce_operation_dead<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceDead<V, (), (), (), (), (), (), (), ()>,
    {
        let index =
            ReduceDeadContinuation::<Next>::new(this as *mut Next).reduce::<U, V, (), (), (), (), (), (), (), ()>();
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
    pub unsafe fn reduce_operation_debug_break<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceDebugBreak<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceDebugBreakContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceDebugPrint<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceDebugPrintContinuation::<Next>::new(this as *mut Next)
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
        let index = ReduceDeoptimizeContinuation::<Next>::new(this as *mut Next)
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
        let index = ReduceDeoptimizeIfContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceDoubleArrayMinMax<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceDoubleArrayMinMaxContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_ensure_writable_fast_elements<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceEnsureWritableFastElements<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceEnsureWritableFastElementsContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_extern_convert_any<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: bool,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceExternConvertAny<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceExternConvertAnyContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_find_ordered_hash_entry<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceFindOrderedHashEntry<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceFindOrderedHashEntryContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_float64_same_value<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceFloat64SameValue<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceFloat64SameValueContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_float_is<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: ReduceFloatIs<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceFloatIsContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_float_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: FloatUnaryOpKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: ReduceFloatUnary<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceFloatUnaryContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_frame_constant<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: FrameConstantOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceFrameConstant<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceFrameConstantContinuation::<Next>::new(this as *mut Next)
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceFrameState<Ts0, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceFrameStateContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_get_continuation_preserved_embedder_data<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceGetContinuationPreservedEmbedderData<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceGetContinuationPreservedEmbedderDataContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceGlobalGet<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceGlobalGetContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_global_set<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const WasmGlobal,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceGlobalSet<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceGlobalSetContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_is_null<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceIsNull<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceIsNullContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_is_root_constant<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RootIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceIsRootConstant<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceIsRootConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_js_stack_check<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceJsStackCheckWithArgs<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceJSStackCheckContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_load<T: Copy, U: Copy, V: Copy>(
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadWithArgs<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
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
    pub unsafe fn reduce_operation_load_data_view_element<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadDataViewElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5,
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
    pub unsafe fn reduce_operation_load_external_pointer<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: CppHeapPointerTagRange,
    ) -> OpIndex
    where
        T: ReduceLoadExternalPointer<OpIndex, CppHeapPointerTagRange, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceLoadExternalPointerContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, CppHeapPointerTagRange, T, V, (), (), (), (), (), (), ()>(args, args_2);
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadFieldByIndex<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadFieldByIndexContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_load_message<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: OpIndex) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadMessage<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadMessageContinuation::<Next>::new(this as *mut Next)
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
        let index = ReduceLoadRootRegisterContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadStackArgument<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadStackArgumentContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_load_stack_pointer<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadStackPointer<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadStackPointerContinuation::<Next>::new(this as *mut Next)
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
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadTrustedPointer<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadTrustedPointerContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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
    pub unsafe fn reduce_operation_load_typed_element<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceLoadTypedElement<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceLoadTypedElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_major_gc_for_compiler_testing<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: ReduceMajorGcForCompilerTesting<OpIndex, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceMajorGCForCompilerTestingContinuation::<Next>::new(this as *mut Next)
            .reduce::<T, V, (), (), (), (), (), (), ()>();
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
    pub unsafe fn reduce_operation_make_tuple<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceMakeTuple<Ts0, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceMakeTupleContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, U, V, (), (), (), (), (), (), (), ()>(args);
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceMaybeGrowFastElements<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceMaybeGrowFastElementsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7,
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
    pub unsafe fn reduce_operation_memory_barrier<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: AtomicMemoryOrder,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceMemoryBarrier<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceMemoryBarrierContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_memory_copy<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceMemoryCopy<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceMemoryCopyContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_memory_fill<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceMemoryFill<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceMemoryFillContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_new_arguments_elements<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceNewArgumentsElements<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceNewArgumentsElementsContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_new_array<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NewArrayOpKind,
        args_3: AllocationType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceNewArray<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceNewArrayContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_new_cons_string<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceNewConsString<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceNewConsStringContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_null<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: ValueType) -> OpIndex
    where
        T: ReduceNull<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index =
            ReduceNullContinuation::<Next>::new(this as *mut Next).reduce::<T, V, (), (), (), (), (), (), ()>(args);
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
        T: ReduceObjectIs<OpIndex, V, (), (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceObjectIsContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_object_is_numeric_value<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceObjectIsNumericValue<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceObjectIsNumericValueContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_osr_value<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: i32) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceOsrValue<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceOsrValueContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_overflow_checked_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceOverflowCheckedUnary<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceOverflowCheckedUnaryContinuation::<Next>::new(this as *mut Next)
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
        let index = ReduceParameterContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReducePause<V, (), (), (), (), (), (), (), ()>,
    {
        let index =
            ReducePauseContinuation::<Next>::new(this as *mut Next).reduce::<U, V, (), (), (), (), (), (), (), ()>();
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
    pub unsafe fn reduce_operation_prepare_for_loop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReducePrepareForLoop<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReducePrepareForLoopContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_process_wasm_argument<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceProcessWasmArgument<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceProcessWasmArgumentContinuation::<Next>::new(this as *mut Next)
            .reduce_op_index::<U, V, (), (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_retain<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: OpIndex) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceRetain<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceRetainContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_return<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceReturn<OpIndex, Vector<OpIndex>, V, (), (), (), (), (), (), ()>,
    {
        let index = ReduceReturnContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, Vector<OpIndex>, U, V, (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_root_constant<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: RootIndex) -> OpIndex
    where
        T: ReduceRootConstant<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceRootConstantContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_rtt_canon<Ts0: Copy, T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: Ts0,
        args_2: ModuleTypeIndex,
    ) -> OpIndex
    where
        T: ReduceRttCanon<Ts0, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceRttCanonContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, T, V, (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_runtime_abort<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: AbortReason,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceRuntimeAbort<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceRuntimeAbortContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_same_value<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOpMode,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSameValue<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSameValueContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSelect<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSelectContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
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
    pub unsafe fn reduce_operation_set_continuation_preserved_embedder_data<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSetContinuationPreservedEmbedderData<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSetContinuationPreservedEmbedderDataContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_set_stack_pointer<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSetStackPointer<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSetStackPointerContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args);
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
        T: ReduceShift<Ts0, Ts1, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceShiftContinuation::<Next>::new(this as *mut Next)
            .reduce::<Ts0, Ts1, T, V, (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_simd128_binop<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOpKind,
    ) -> OpIndex
    where
        T: ReduceSimd128Binop<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceSimd128BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, T, V, (), (), (), W, (), (), (), (), ()>(args, args_2, args_3);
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
        T: ReduceSimd128Constant<array<u8, 16>, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceSimd128ConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<array<u8, 16>, T, V, (), (), (), (), (), (), ()>(args);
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
    pub unsafe fn reduce_operation_simd128_extract_lane<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128ExtractLane<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128ExtractLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_simd128_lane_memory<T: Copy, U: Copy, V: Copy, W: Copy>(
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128LaneMemory<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128LaneMemoryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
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
    pub unsafe fn reduce_operation_simd128_load_pair_deinterleave<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadPairDeinterleaveOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128LoadPairDeinterleave<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSimd128LoadPairDeinterleaveContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_simd128_load_transform<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: Simd128LoadTransformOpTransformKind,
        args_5: i32,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128LoadTransform<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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

    #[cfg(not(feature = "libv8.so"))]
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128MoveLane<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSimd128MoveLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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
    pub unsafe fn reduce_operation_simd128_reduce<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ReduceOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128Reduce<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSimd128ReduceContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_simd128_replace_lane<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128ReplaceLane<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128ReplaceLaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_simd128_shift<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128Shift<OpIndex, OpIndex, V, (), (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSimd128ShiftContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_simd128_shuffle<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128Shuffle<OpIndex, array<u8, 16>, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128ShuffleContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, array<u8, 16>, U, V, (), (), (), (), (), W, (), (), (), ()>(
                args, args_2, args_3, args_4,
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
    pub unsafe fn reduce_operation_simd128_splat<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128SplatOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128Splat<OpIndex, V, (), (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceSimd128SplatContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_simd128_ternary<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128Ternary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128TernaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_simd128_test<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128TestOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128Test<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128TestContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_simd128_unary<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128UnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd128Unary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd128UnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_simd256_binop<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256BinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Binop<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
        T: ReduceSimd256Constant<array<u8, 32>, V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceSimd256ConstantContinuation::<Next>::new(this as *mut Next)
            .reduce::<array<u8, 32>, T, V, (), (), (), (), (), (), ()>(args);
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
    pub unsafe fn reduce_operation_simd256_extract128_lane<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Extract128Lane<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256Extract128LaneContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_simd256_load_transform<T: Copy, U: Copy, V: Copy, W: Copy>(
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
        U: ReduceSimd256LoadTransform<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256LoadTransformContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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
    pub unsafe fn reduce_operation_simd256_shift<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256ShiftOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Shift<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256ShiftContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_simd256_shufd<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: u8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Shufd<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256ShufdContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_simd256_shufps<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: u8,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Shufps<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256ShufpsContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
        let index = ReduceSimd256SplatContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_simd256_ternary<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Ternary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256TernaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_simd256_unary<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd256UnaryOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Unary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256UnaryContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_simd256_unpack<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimd256Unpack<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimd256UnpackContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_simd_pack128_to256<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceSimdPack128To256<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceSimdPack128To256Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_stack_pointer_greater_than<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: StackCheckKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStackPointerGreaterThan<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceStackPointerGreaterThanContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_stack_slot<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStackSlot<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStackSlotContinuation::<Next>::new(this as *mut Next)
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
        let index = ReduceStaticAssertContinuation::<Next>::new(this as *mut Next)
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
        T: ReduceStoreWithArgs<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceStoreContinuation::<Next>::new(this as *mut Next).reduce::<T, V, (), (), (), (), (), (), ()>(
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStoreDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStoreDataViewElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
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
    pub unsafe fn reduce_operation_store_message<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStoreMessage<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStoreMessageContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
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
        let index = ReduceStoreTypedElementContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_string_as_wtf16<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringAsWtf16<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceStringAsWtf16Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args);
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
    pub unsafe fn reduce_operation_string_at<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringAt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringAtContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_string_comparison<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringComparison<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringComparisonContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_string_concat<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringConcat<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringConcatContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_string_from_code_point_at<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringFromCodePointAt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringFromCodePointAtContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_string_index_of<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringIndexOf<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringIndexOfContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_string_length<T: Copy, U: Copy, V: Copy>(this: *mut Self, args: OpIndex) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringLength<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringLengthContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringOrOddballStrictEqual<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringOrOddballStrictEqualContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_string_prepare_for_get_code_unit<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringPrepareForGetCodeUnit<OpIndex, V, (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceStringPrepareForGetCodeUnitContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), W, (), (), (), ()>(args);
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
    pub unsafe fn reduce_operation_string_slice<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringSlice<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringSliceContinuation::<Next>::new(this as *mut Next)
            .reduce_op_index::<U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_string_substring<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStringSubstring<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStringSubstringContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_struct_atomic_rmw<T: Copy, U: Copy, V: Copy, W: Copy>(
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStructAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceStructAtomicRMWContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStructGet<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStructGetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceStructSet<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceStructSetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_tagged_bitcast<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTaggedBitcast<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTaggedBitcastContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_tail_call<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTailCall<OpIndex, Vector<OpIndex>, V, (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceTailCallContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, Vector<OpIndex>, U, V, (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTransitionAndStoreArrayElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTransitionAndStoreArrayElementContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(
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
    pub unsafe fn reduce_operation_transition_elements_kind<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTransitionElementsKind<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTransitionElementsKindContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_transition_elements_kind_or_check_map<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTransitionElementsKindOrCheckMap<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTransitionElementsKindOrCheckMapContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_trap_if<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTrapIf<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTrapIfContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_truncate_js_primitive_to_untagged<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOpUntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOpInputAssumptions,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTruncateJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTruncateJSPrimitiveToUntaggedContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_truncate_js_primitive_to_word32_or_deopt<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOpJSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTruncateJsPrimitiveToWord32OrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_try_change<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTryChange<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceTryChangeContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_typed_array_length<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ElementsKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceTypedArrayLength<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceTypedArrayLengthContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_unreachable<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: ReduceUnreachable<V, (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceUnreachableContinuation::<Next>::new(this as *mut Next).reduce::<T, V, (), (), (), (), ()>();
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
    pub unsafe fn reduce_operation_wasm_allocate_array<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: *const ArrayType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmAllocateArray<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceWasmAllocateArrayContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_wasm_allocate_struct<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmAllocateStruct<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceWasmAllocateStructContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_wasm_fx_arg_buffer<T: Copy, U: Copy, V: Copy>(this: *mut Self) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmFxArgBuffer<V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWasmFXArgBufferContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_wasm_inc_coverage_counter<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: usize,
    ) -> OpIndex
    where
        T: ReduceWasmIncCoverageCounter<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceWasmIncCoverageCounterContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_wasm_ref_func<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: u32,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmRefFunc<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWasmRefFuncContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_wasm_stack_check<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: JSStackCheckOpKind,
    ) -> OpIndex
    where
        T: ReduceWasmStackCheckWithArgs<V, (), (), (), (), (), (), ()>,
        U: OutputGraph + GraphZone,
        Self: Asm<U>,
    {
        let index = ReduceWasmStackCheckContinuation::<Next>::new(this as *mut Next)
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmTrap<OptionalOpIndex, V, (), (), (), (), (), (), ()>,
    {
        let index = ReduceWasmTrapContinuation::<Next>::new(this as *mut Next)
            .reduce::<OptionalOpIndex, U, V, (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_wasm_type_annotation<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: ValueType,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmTypeAnnotation<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWasmTypeAnnotationContinuation::<Next>::new(this as *mut Next)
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
    pub unsafe fn reduce_operation_wasm_type_cast<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmTypeCast<OpIndex, OptionalOpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWasmTypeCastContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, OptionalOpIndex, U, V, (), (), (), (), (), (), (), ()>(
                args, args_2, args_3, args_4,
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
    pub unsafe fn reduce_operation_wasm_type_check<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceWasmTypeCheckContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OptionalOpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
    pub unsafe fn reduce_operation_weak_collection_get<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWeakCollectionGet<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWeakCollectionGetContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, OpIndex, U, V, (), (), (), (), (), (), (), ()>(args, args_2);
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
    pub unsafe fn reduce_operation_word32_pair_binop<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWord32PairBinop<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWord32PairBinopContinuation::<Next>::new(this as *mut Next)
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_word64_add3<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWord64Add3<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceWord64Add3Continuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_word64_add_sub128_binop<T: Copy, U: Copy, V: Copy, W: Copy>(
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
        U: ReduceWord64AddSub128Binop<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceWord64AddSub128BinopContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3, args_4, args_5);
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
    pub unsafe fn reduce_operation_word64_mul_wide<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWord64MulWide<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
    {
        let index = ReduceWord64MulWideContinuation::<Next>::new(this as *mut Next)
            .reduce::<OpIndex, U, V, (), (), (), (), (), W, (), (), (), ()>(args, args_2, args_3);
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
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWordBinopDeoptOnOverflow<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWordBinopDeoptOnOverflowContinuation::<Next>::new(this as *mut Next)
            .reduce::<U, V, (), (), (), (), (), (), (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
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
    pub unsafe fn reduce_operation_word_unary<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        args: OpIndex,
        args_2: WordUnaryOpKind,
        args_3: WordRepresentation,
    ) -> OpIndex
    where
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
        U: ReduceWordUnary<OpIndex, V, (), (), (), (), (), (), (), ()>,
    {
        let index = ReduceWordUnaryContinuation::<Next>::new(this as *mut Next)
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation<
        Op: Copy,
        Continuation: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
        T2_6: Copy,
        T2_7: Copy,
        T2_8: Copy,
        T2_9: Copy,
        T2_10: Copy,
        T2_11: Copy,
        T2_12: Copy,
        T2_13: Copy,
        T2_14: Copy,
        T2_15: Copy,
        T2_16: Copy,
        T2_17: Copy,
        T2_18: Copy,
        T2_19: Copy,
        T2_20: Copy,
        T2_21: Copy,
        T2_22: Copy,
        T2_23: Copy,
    >(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Op,
    ) -> OpIndex
    where
        Continuation:
            ReduceInputGraph<Op, T, U, T2_17, T2_21, T2_22, T2_23, T2_7, T2_8, (), (), T2_9, T2_10> + New<Next>,
        Op: OutputsRep,
        Self: GetType + RefineTypeFromInputGraph,
    {
        let og_index = <Continuation as ReduceInputGraph<
            Op,
            T,
            U,
            T2_17,
            T2_21,
            T2_22,
            T2_23,
            T2_7,
            T2_8,
            (),
            (),
            T2_9,
            T2_10,
        >>::reduce_input_graph(
            &mut <Continuation as New<Next>>::new(this as *mut Next), ig_index, operation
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
            let og_type = <Self as GetType>::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                <Self as RefineTypeFromInputGraph>::refine_type_from_input_graph(
                    this,
                    og_index,
                    &raw const og_type,
                    &raw const ig_type,
                );
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn bind<T: Copy>(this: *mut Self, new_block: *mut Block)
    where
        T: GraphZone + OutputGraph,
        Self: Asm<T>,
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
            ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
            ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
    {
        // Seal the current block first.
        if !<SnapshotTable<Type>>::is_sealed(&raw mut (*this).table) {
            // If we bind a new block while the previous one is still unsealed, we
            // finalize it.
            let a = <SnapshotTable<Type>>::seal(&raw mut (*this).table);
            optional::<SnapshotTableSnapshot<Type>>::assign_v(
                GrowingSidetable::<optional<SnapshotTableSnapshot<Type>>, BlockIndex>::index(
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
            let mut pred_snapshot = *GrowingSidetable::<optional<SnapshotTableSnapshot<Type>>, BlockIndex>::index(
                &raw mut (*this).block_to_snapshot_mapping.base,
                Block::index(pred),
            );
            ZoneVector::<SnapshotTableSnapshot<Type>>::push_back_copy(
                &raw mut (*this).predecessors,
                optional::<SnapshotTableSnapshot<Type>>::value_mut(&raw mut pred_snapshot),
            );
            PredecessorIterator::inc(&raw mut begin);
        }
        reverse::<*mut SnapshotTableSnapshot<Type>, 0>(
            ZoneVector::<SnapshotTableSnapshot<Type>>::begin_mut(&raw mut (*this).predecessors),
            ZoneVector::<SnapshotTableSnapshot<Type>>::end_mut(&raw mut (*this).predecessors),
        );
        // Start a new snapshot for this block by merging information from
        // predecessors.
        {
            let merge_types = move |_: SnapshotTableKey<Type, NoKeyData>, predecessors: ConstVector<Type>| -> Type {
                let mut result_type = *predecessors.index(0);
                for i in 1..predecessors.size() {
                    result_type = Type::least_upper_bound(
                        &raw const result_type,
                        predecessors.index(i),
                        <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
                    );
                }
                result_type
            };
            <SnapshotTable<Type>>::start_new_snapshot_closure(
                &raw mut (*this).table,
                vector_of::<ZoneVector<SnapshotTableSnapshot<Type>>, SnapshotTableSnapshot<Type>>(
                    &raw mut (*this).predecessors,
                )
                .to_snapshot_table_snapshot_vector(),
                merge_types,
                &NoChangeCallback { _empty: 0 },
            );
        }
        // Check if the predecessor is a branch that allows us to refine a few
        // types.
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::RefineFromInputGraph) {
            if Block::predecessor_count(new_block) == 1 {
                let predecessor = Block::last_predecessor(new_block);
                let terminator = Block::last_operation_mut(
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
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
            ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
        __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
            ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
        T: OutputGraph + GraphZone,
        Self: Asm<T>,
    {
        rt::local!(refinements, BranchRefinements);
        {
            rt::temp!(t, function_3<*mut OpIndex, Type>);
            rt::temp!(t_2, function_5<*const __policy_storage, *mut OpIndex, *const Type>);
            function_3::<*mut OpIndex, Type>::construct_2::<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>(
                t.p(),
                TypeInferenceReducerRefineTypesAfterBranchClosure_2::<Next> { this_: this },
            );
            BranchRefinements::construct(refinements, t.live(), {
                function_5::<*const __policy_storage, *mut OpIndex, *const Type>::construct::<
                    TypeInferenceReducerRefineTypesAfterBranchClosure<Next>,
                >(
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
        let mut key_opt = *GrowingOpIndexSidetable::<optional<SnapshotTableKey<Type, NoKeyData>>>::index_mut(
            &raw mut (*this).op_to_key_mapping,
            op,
        );
        // We might not have a key for this value, because we are running in a mode
        // where we don't type all operations.
        if key_opt.base.base.base.base.base.has_value() {
            <SnapshotTable<Type>>::set(
                &raw mut (*this).table,
                *optional::<SnapshotTableKey<Type, NoKeyData>>::deref_mut(&raw mut key_opt),
                *type_,
            );
            // TODO(nicohartmann@): One could push the refined type deeper into the
            // operations.
        }
    }

    #[inline]
    pub unsafe fn get_type_or_invalid(this: *mut Self, index: OpIndex) -> Type {
        let mut key = *GrowingOpIndexSidetable::<optional<SnapshotTableKey<Type, NoKeyData>>>::index_mut(
            &raw mut (*this).op_to_key_mapping,
            index,
        );
        if key.to_bool() {
            return *<SnapshotTable<Type>>::get(
                &raw const (*this).table,
                *optional::<SnapshotTableKey<Type, NoKeyData>>::deref_mut(&raw mut key),
            );
        }
        Type::invalid()
    }

    #[inline]
    pub unsafe fn get_tuple_type<T: Copy>(this: *mut Self, tuple: *const MakeTupleOp) -> Type
    where
        Self: GetType + Asm<T>,
        T: GraphZone,
    {
        rt::object!(SmallVector<Type, 4>, tuple_types = <SmallVector<Type, 4>>::construct::<{ INLINE_SIZE_4 }>());
        let range = OperationT::<MakeTupleOp>::inputs_2(tuple as *const OperationT<MakeTupleOp>);
        for input in rt::values(range.begin(), range.end()) {
            <SmallVector<Type, 4>>::push_back(tuple_types, <Self as GetType>::get_type(this, input));
        }
        TupleType::tuple(
            vector_of::<SmallVector<Type, 4>, Type>(tuple_types),
            <T as GraphZone>::graph_zone(<Self as Asm<T>>::asm(this)),
        )
        .base
    }

    #[inline]
    pub unsafe fn set_type(
        this: *mut Self,
        index: OpIndex,
        result_type: *const Type,
        is_fallback_for_unsupported_operation: bool,
    ) {
        let mut key_opt = *GrowingOpIndexSidetable::<optional<SnapshotTableKey<Type, NoKeyData>>>::index_mut(
            &raw mut (*this).op_to_key_mapping,
            index,
        );
        if key_opt.to_bool() {
            <SnapshotTable<Type>>::set(
                &raw mut (*this).table,
                *optional::<SnapshotTableKey<Type, NoKeyData>>::deref_mut(&raw mut key_opt),
                *result_type,
            );
            let to = GrowingOpIndexSidetable::<Type>::index_mut((*this).output_graph_types, index);
            *to = *result_type;
        } else {
            let key = <SnapshotTable<Type>>::new_key_2::<16>(&raw mut (*this).table, Type::none());
            optional::<SnapshotTableKey<Type, NoKeyData>>::assign_v(
                GrowingOpIndexSidetable::<optional<SnapshotTableKey<Type, NoKeyData>>>::index_mut(
                    &raw mut (*this).op_to_key_mapping,
                    index,
                ),
                key,
            );
            <SnapshotTable<Type>>::set(&raw mut (*this).table, key, *result_type);
            let to = GrowingOpIndexSidetable::<Type>::index_mut((*this).output_graph_types, index);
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

impl TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerAssertTypesReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = ReduceBranchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
            this as *mut AssemblerOpInterfaceAssertTypesReducer,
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
    pub unsafe fn reduce_operation_call(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: ConstVector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let index = ReduceCallContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
            this as *mut AssemblerOpInterfaceAssertTypesReducer,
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
    pub unsafe fn reduce_operation_call_2(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let index = ReduceCallContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
            this as *mut AssemblerOpInterfaceAssertTypesReducer,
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
        let index = ReduceCatchBlockBeginContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, AssemblerAssertTypesReducer, List1, ()>().base;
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
        let index = ReduceFastApiCallContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
            this as *mut AssemblerOpInterfaceAssertTypesReducer,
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
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceGenericBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6).base;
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceGenericUnopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5).base;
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_operation_goto(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        let index = ReduceGotoContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), (), ()>(args, args_2).base;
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
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceLoadDictionaryFieldContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9).base;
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
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceStringLocaleCompareIntlContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7).base;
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceStringToCaseIntlContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<OpIndex, OpIndex, OpIndex, V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5).base;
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
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = ReduceSwitchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
            this as *mut AssemblerOpInterfaceAssertTypesReducer,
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceToNumberOrNumericContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer).reduce::<V<Any>, ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, (), ()>(args, args_2, args_3, args_4, args_5).base;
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
    pub unsafe fn reduce_input_graph_operation_abort_csa_dcheck_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceAbortCSADcheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceAbortCSADcheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<AbortCSADcheckOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_allocate_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex {
        let og_index =
            ReduceAllocateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceAllocateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<AllocateOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_any_convert_extern_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex {
        let og_index =
            ReduceAnyConvertExternContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceAnyConvertExternContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<AnyConvertExternOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_arguments_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex {
        let og_index = ReduceArgumentsLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_arguments_length_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceArgumentsLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ArgumentsLengthOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        let og_index =
            ReduceArrayAtomicRMWContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceArrayAtomicRMWContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ArrayAtomicRMWOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex {
        let og_index =
            ReduceArrayGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceArrayGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ArrayGetOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex {
        let og_index =
            ReduceArrayLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceArrayLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ArrayLengthOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_array_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex {
        let og_index =
            ReduceArraySetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceArraySetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ArraySetOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assert_not_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex {
        let og_index =
            ReduceAssertNotNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceAssertNotNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<AssertNotNullOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_assume_map_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex {
        let og_index =
            ReduceAssumeMapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceAssumeMapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<AssumeMapOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex {
        let og_index =
            ReduceAtomicRMWContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceAtomicRMWContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<AtomicRMWOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_atomic_word32_pair_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex {
        let og_index = ReduceAtomicWord32PairContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_atomic_word32_pair_op::<AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceAtomicWord32PairContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<AtomicWord32PairOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceBigIntBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_bigint_binop_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceBigIntBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<BigIntBinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex {
        let og_index = ReduceBigIntComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_bigint_comparison_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceBigIntComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<BigIntComparisonOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bigint_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceBigIntUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_bigint_unary_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceBigIntUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<BigIntUnaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_bitcast_word32_pair_to_float64_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        let og_index = ReduceBitcastWord32PairToFloat64Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceBitcastWord32PairToFloat64Continuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<BitcastWord32PairToFloat64Op>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_branch_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BranchOp,
    ) -> OpIndex {
        let og_index = ReduceBranchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            (),
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceBranchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<BranchOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_catch_block_begin_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex {
        let og_index = ReduceCatchBlockBeginContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_value_numbering_reducer(&mut ReduceCatchBlockBeginContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CatchBlockBeginOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        let og_index = ReduceChangeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceChangeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ChangeOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_change_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        let og_index =
            ReduceChangeOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceChangeOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ChangeOrDeoptOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_equals_internalized_string_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        let og_index = ReduceCheckEqualsInternalizedStringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_equals_internalized_string_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceCheckEqualsInternalizedStringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CheckEqualsInternalizedStringOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_homomorphic_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex {
        let og_index = ReduceCheckHomomorphicContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_homomorphic_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceCheckHomomorphicContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CheckHomomorphicOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maglev_type_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        let og_index = ReduceCheckMaglevTypeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_maglev_type_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceCheckMaglevTypeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CheckMaglevTypeOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_maps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex {
        let og_index =
            ReduceCheckMapsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_maps_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceCheckMapsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CheckMapsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_check_turboshaft_type_of_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        let og_index = ReduceCheckTurboshaftTypeOfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_check_turboshaft_type_of_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, (), AssemblerAssertTypesReducer>(&mut ReduceCheckTurboshaftTypeOfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CheckTurboshaftTypeOfOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_checked_closure_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex {
        let og_index = ReduceCheckedClosureContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_checked_closure_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceCheckedClosureContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CheckedClosureOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comment_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex {
        let og_index = ReduceCommentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceCommentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CommentOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_compare_maps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex {
        let og_index =
            ReduceCompareMapsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_compare_maps_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceCompareMapsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<CompareMapsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ComparisonOp,
    ) -> OpIndex {
        let og_index =
            ReduceComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index_2::<
                AssertTypesReducer,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ComparisonOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConstantOp,
    ) -> OpIndex {
        let og_index = ReduceConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_value_numbering_reducer(&mut ReduceConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ConstantOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_object_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        let og_index = ReduceConvertJSPrimitiveToObjectContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_js_primitive_to_object_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceConvertJSPrimitiveToObjectContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ConvertJSPrimitiveToObjectOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        let og_index = ReduceConvertJSPrimitiveToUntaggedContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_js_primitive_to_untagged_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceConvertJSPrimitiveToUntaggedContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ConvertJSPrimitiveToUntaggedOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_js_primitive_to_untagged_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        let og_index = ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_js_primitive_to_untagged_or_deopt_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ConvertJSPrimitiveToUntaggedOrDeoptOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex {
        let og_index = ReduceConvertContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceConvertContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ConvertOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_untagged_to_js_primitive_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        let og_index = ReduceConvertUntaggedToJSPrimitiveContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_untagged_to_js_primitive_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceConvertUntaggedToJSPrimitiveContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ConvertUntaggedToJSPrimitiveOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_convert_word_to_smi_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        let og_index = ReduceConvertWordToSmiOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_convert_word_to_smi_or_deopt_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceConvertWordToSmiOrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ConvertWordToSmiOrDeoptOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_dead_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex {
        let og_index = ReduceDeadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceDeadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<DeadOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_break_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex {
        let og_index =
            ReduceDebugBreakContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceDebugBreakContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<DebugBreakOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_debug_print_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex {
        let og_index =
            ReduceDebugPrintContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceDebugPrintContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<DebugPrintOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_if_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex {
        let og_index = ReduceDeoptimizeIfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_deoptimize_if_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceDeoptimizeIfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<DeoptimizeIfOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_deoptimize_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex {
        let og_index =
            ReduceDeoptimizeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceDeoptimizeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<DeoptimizeOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_double_array_min_max_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        let og_index = ReduceDoubleArrayMinMaxContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_double_array_min_max_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceDoubleArrayMinMaxContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<DoubleArrayMinMaxOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_ensure_writable_fast_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        let og_index = ReduceEnsureWritableFastElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_ensure_writable_fast_elements_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceEnsureWritableFastElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<EnsureWritableFastElementsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_extern_convert_any_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex {
        let og_index =
            ReduceExternConvertAnyContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceExternConvertAnyContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ExternConvertAnyOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_find_ordered_hash_entry_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        let og_index = ReduceFindOrderedHashEntryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_find_ordered_hash_entry_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceFindOrderedHashEntryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<FindOrderedHashEntryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float64_same_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex {
        let og_index = ReduceFloat64SameValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_float64_same_value_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceFloat64SameValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Float64SameValueOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceFloatBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_float_binop_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                (),
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceFloatBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<FloatBinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_is_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex {
        let og_index =
            ReduceFloatIsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_float_is_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceFloatIsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<FloatIsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_float_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceFloatUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceFloatUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<FloatUnaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceFrameConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceFrameConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<FrameConstantOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_frame_state_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        let og_index =
            ReduceFrameStateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceFrameStateContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<FrameStateOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_get_continuation_preserved_embedder_data_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        let og_index = ReduceGetContinuationPreservedEmbedderDataContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_get_continuation_preserved_embedder_data_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceGetContinuationPreservedEmbedderDataContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<GetContinuationPreservedEmbedderDataOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex {
        let og_index =
            ReduceGlobalGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceGlobalGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<GlobalGetOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_global_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex {
        let og_index =
            ReduceGlobalSetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceGlobalSetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<GlobalSetOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_goto_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        let og_index = ReduceGotoContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            (),
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceGotoContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<GotoOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex {
        let og_index = ReduceIsNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceIsNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<IsNullOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_is_root_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceIsRootConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceIsRootConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<IsRootConstantOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_js_stack_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceJSStackCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceJSStackCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<JSStackCheckOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_data_view_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex {
        let og_index = ReduceLoadDataViewElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_data_view_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceLoadDataViewElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadDataViewElementOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_external_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex {
        let og_index = ReduceLoadExternalPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceLoadExternalPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadExternalPointerOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_field_by_index_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        let og_index = ReduceLoadFieldByIndexContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_field_by_index_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceLoadFieldByIndexContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadFieldByIndexOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_message_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadMessageContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_message_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceLoadMessageContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadMessageOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        let og_index = ReduceLoadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceLoadContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_root_register_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadRootRegisterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceLoadRootRegisterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadRootRegisterOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_argument_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex {
        let og_index = ReduceLoadStackArgumentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_stack_argument_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceLoadStackArgumentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadStackArgumentOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_stack_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadStackPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceLoadStackPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadStackPointerOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_trusted_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        let og_index =
            ReduceLoadTrustedPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceLoadTrustedPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadTrustedPointerOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_load_typed_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex {
        let og_index = ReduceLoadTypedElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_load_typed_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceLoadTypedElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<LoadTypedElementOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_major_gc_for_compiler_testing_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        let og_index = ReduceMajorGCForCompilerTestingContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceMajorGCForCompilerTestingContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<MajorGCForCompilerTestingOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_make_tuple_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex {
        let og_index =
            ReduceMakeTupleContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceMakeTupleContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<MakeTupleOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_maybe_grow_fast_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        let og_index = ReduceMaybeGrowFastElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_maybe_grow_fast_elements_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceMaybeGrowFastElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<MaybeGrowFastElementsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_barrier_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex {
        let og_index =
            ReduceMemoryBarrierContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceMemoryBarrierContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<MemoryBarrierOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_copy_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex {
        let og_index =
            ReduceMemoryCopyContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceMemoryCopyContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<MemoryCopyOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_memory_fill_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex {
        let og_index =
            ReduceMemoryFillContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceMemoryFillContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<MemoryFillOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_arguments_elements_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        let og_index = ReduceNewArgumentsElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_new_arguments_elements_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceNewArgumentsElementsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<NewArgumentsElementsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_array_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex {
        let og_index =
            ReduceNewArrayContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_new_array_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceNewArrayContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<NewArrayOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_new_cons_string_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex {
        let og_index = ReduceNewConsStringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_new_cons_string_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceNewConsStringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<NewConsStringOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_null_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex {
        let og_index = ReduceNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceNullContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<NullOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_numeric_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        let og_index = ReduceObjectIsNumericValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_object_is_numeric_value_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceObjectIsNumericValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ObjectIsNumericValueOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_object_is_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex {
        let og_index = ReduceObjectIsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_2::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceObjectIsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ObjectIsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_osr_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex {
        let og_index =
            ReduceOsrValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceOsrValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<OsrValueOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        let og_index = ReduceOverflowCheckedBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_overflow_checked_binop_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, (), AssemblerAssertTypesReducer>(&mut ReduceOverflowCheckedBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<OverflowCheckedBinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_overflow_checked_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        let og_index = ReduceOverflowCheckedUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceOverflowCheckedUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<OverflowCheckedUnaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_parameter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        let og_index =
            ReduceParameterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_parameter_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceParameterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ParameterOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_pause_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex {
        let og_index = ReducePauseContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReducePauseContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<PauseOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_prepare_for_loop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex {
        let og_index =
            ReducePrepareForLoopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReducePrepareForLoopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<PrepareForLoopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_process_wasm_argument_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        let og_index = ReduceProcessWasmArgumentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_process_wasm_argument_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceProcessWasmArgumentContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ProcessWasmArgumentOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_retain_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex {
        let og_index = ReduceRetainContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceRetainContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<RetainOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_return_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex {
        let og_index = ReduceReturnContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceReturnContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ReturnOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_root_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceRootConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceRootConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<RootConstantOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_rtt_canon_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex {
        let og_index =
            ReduceRttCanonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceRttCanonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<RttCanonOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_runtime_abort_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex {
        let og_index = ReduceRuntimeAbortContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_runtime_abort_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceRuntimeAbortContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<RuntimeAbortOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_same_value_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex {
        let og_index =
            ReduceSameValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_same_value_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSameValueContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<SameValueOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_select_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex {
        let og_index = ReduceSelectContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            &mut ReduceSelectContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<SelectOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_continuation_preserved_embedder_data_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        let og_index = ReduceSetContinuationPreservedEmbedderDataContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_set_continuation_preserved_embedder_data_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceSetContinuationPreservedEmbedderDataContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<SetContinuationPreservedEmbedderDataOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_set_stack_pointer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex {
        let og_index =
            ReduceSetStackPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSetStackPointerContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<SetStackPointerOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex {
        let og_index = ReduceShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<ShiftOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex {
        let og_index = ReduceSimd128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_simd128_binop_op::<AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>(&mut ReduceSimd128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128BinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd128ConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128ConstantOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_extract_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ExtractLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128ExtractLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128ExtractLaneOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_lane_memory_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128LaneMemoryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128LaneMemoryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128LaneMemoryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_pair_deinterleave_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        let og_index = ReduceSimd128LoadPairDeinterleaveContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceSimd128LoadPairDeinterleaveContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128LoadPairDeinterleaveOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        let og_index = ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceSimd128LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128LoadTransformOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_move_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128MoveLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128MoveLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128MoveLaneOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_reduce_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ReduceContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128ReduceContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128ReduceOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_replace_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ReplaceLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128ReplaceLaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128ReplaceLaneOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128ShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128ShiftOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_shuffle_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128ShuffleContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128ShuffleContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128ShuffleOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_splat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128SplatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128SplatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128SplatOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_ternary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128TernaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128TernaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128TernaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_test_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128TestContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128TestContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128TestOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd128_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd128UnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd128UnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd128UnaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256BinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_constant_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceSimd256ConstantContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256ConstantOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_extract128_lane_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        let og_index = ReduceSimd256Extract128LaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceSimd256Extract128LaneContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256Extract128LaneOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_load_transform_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        let og_index = ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceSimd256LoadTransformContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256LoadTransformOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shift_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256ShiftContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256ShiftOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufd_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ShufdContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256ShufdContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256ShufdOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_shufps_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256ShufpsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256ShufpsContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256ShufpsOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_splat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256SplatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256SplatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256SplatOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_ternary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256TernaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256TernaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256TernaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256UnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256UnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256UnaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd256_unpack_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex {
        let og_index =
            ReduceSimd256UnpackContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimd256UnpackContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Simd256UnpackOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_simd_pack128_to256_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex {
        let og_index =
            ReduceSimdPack128To256Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceSimdPack128To256Continuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<SimdPack128To256Op>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_pointer_greater_than_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        let og_index = ReduceStackPointerGreaterThanContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStackPointerGreaterThanContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StackPointerGreaterThanOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_stack_slot_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex {
        let og_index =
            ReduceStackSlotContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStackSlotContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StackSlotOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_static_assert_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex {
        let og_index =
            ReduceStaticAssertContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStaticAssertContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StaticAssertOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_data_view_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex {
        let og_index = ReduceStoreDataViewElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_data_view_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStoreDataViewElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StoreDataViewElementOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_message_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex {
        let og_index = ReduceStoreMessageContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_message_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStoreMessageContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StoreMessageOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        let og_index = ReduceStoreContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_op::<
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            AssemblerAssertTypesReducer,
            UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceStoreContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StoreOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_store_typed_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex {
        let og_index = ReduceStoreTypedElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_store_typed_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStoreTypedElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StoreTypedElementOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_as_wtf16_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex {
        let og_index =
            ReduceStringAsWtf16Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStringAsWtf16Continuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringAsWtf16Op>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_at_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex {
        let og_index =
            ReduceStringAtContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_at_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStringAtContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringAtOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_comparison_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex {
        let og_index = ReduceStringComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_comparison_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringComparisonContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringComparisonOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_concat_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex {
        let og_index = ReduceStringConcatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_concat_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringConcatContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringConcatOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_from_code_point_at_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        let og_index = ReduceStringFromCodePointAtContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_from_code_point_at_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringFromCodePointAtContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringFromCodePointAtOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_index_of_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex {
        let og_index = ReduceStringIndexOfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_index_of_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringIndexOfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringIndexOfOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex {
        let og_index = ReduceStringLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_length_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringLengthOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_or_oddball_strict_equal_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        let og_index = ReduceStringOrOddballStrictEqualContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_or_oddball_strict_equal_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringOrOddballStrictEqualContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringOrOddballStrictEqualOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_prepare_for_get_code_unit_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        let og_index = ReduceStringPrepareForGetCodeUnitContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringPrepareForGetCodeUnitContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringPrepareForGetCodeUnitOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_slice_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex {
        let og_index =
            ReduceStringSliceContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_slice_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStringSliceContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringSliceOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_string_substring_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex {
        let og_index = ReduceStringSubstringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_string_substring_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceStringSubstringContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StringSubstringOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_atomic_rmw_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex {
        let og_index =
            ReduceStructAtomicRMWContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStructAtomicRMWContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StructAtomicRMWOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex {
        let og_index =
            ReduceStructGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStructGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StructGetOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_struct_set_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex {
        let og_index =
            ReduceStructSetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceStructSetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<StructSetOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_switch_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SwitchOp,
    ) -> OpIndex {
        let og_index = ReduceSwitchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
            AssemblerAssertTypesReducer,
            List1,
            AssertTypesReducer,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
            EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>,
            (),
            AssemblerAssertTypesReducer,
        >(
            &mut ReduceSwitchContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                this as *mut AssemblerOpInterfaceAssertTypesReducer,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<SwitchOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_tagged_bitcast_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        let og_index =
            ReduceTaggedBitcastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceTaggedBitcastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TaggedBitcastOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_tail_call_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex {
        let og_index =
            ReduceTailCallContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceTailCallContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TailCallOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_and_store_array_element_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        let og_index = ReduceTransitionAndStoreArrayElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_transition_and_store_array_element_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceTransitionAndStoreArrayElementContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TransitionAndStoreArrayElementOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex {
        let og_index = ReduceTransitionElementsKindContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_transition_elements_kind_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceTransitionElementsKindContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TransitionElementsKindOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_transition_elements_kind_or_check_map_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        let og_index = ReduceTransitionElementsKindOrCheckMapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_transition_elements_kind_or_check_map_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceTransitionElementsKindOrCheckMapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TransitionElementsKindOrCheckMapOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_trap_if_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex {
        let og_index =
            ReduceTrapIfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_trap_if_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceTrapIfContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TrapIfOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_untagged_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        let og_index = ReduceTruncateJSPrimitiveToUntaggedContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceTruncateJSPrimitiveToUntaggedContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TruncateJSPrimitiveToUntaggedOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_truncate_js_primitive_to_word32_or_deopt_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        let og_index = ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TruncateJSPrimitiveToWord32OrDeoptOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_try_change_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex {
        let og_index =
            ReduceTryChangeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceTryChangeContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TryChangeOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_typed_array_length_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex {
        let og_index = ReduceTypedArrayLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_typed_array_length_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceTypedArrayLengthContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<TypedArrayLengthOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_unreachable_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex {
        let og_index =
            ReduceUnreachableContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceUnreachableContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<UnreachableOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_array_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmAllocateArrayContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmAllocateArrayContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmAllocateArrayOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_allocate_struct_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmAllocateStructContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmAllocateStructContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmAllocateStructOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_fx_arg_buffer_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmFXArgBufferContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmFXArgBufferContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmFXArgBufferOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_inc_coverage_counter_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        let og_index = ReduceWasmIncCoverageCounterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_wasm_inc_coverage_counter_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, AssemblerAssertTypesReducer>(&mut ReduceWasmIncCoverageCounterContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmIncCoverageCounterOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_ref_func_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmRefFuncContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmRefFuncContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmRefFuncOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_stack_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmStackCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceWasmStackCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmStackCheckOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_trap_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTrapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_wasm_trap_op::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmTrapContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmTrapOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_annotation_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTypeAnnotationContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmTypeAnnotationContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmTypeAnnotationOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_cast_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTypeCastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmTypeCastContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmTypeCastOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_wasm_type_check_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex {
        let og_index =
            ReduceWasmTypeCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWasmTypeCheckContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WasmTypeCheckOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_weak_collection_get_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex {
        let og_index = ReduceWeakCollectionGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_weak_collection_get_op::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceWeakCollectionGetContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WeakCollectionGetOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word32_pair_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceWord32PairBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWord32PairBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Word32PairBinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add3_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        let og_index =
            ReduceWord64Add3Continuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWord64Add3Continuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Word64Add3Op>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_add_sub128_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        let og_index = ReduceWord64AddSub128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceWord64AddSub128BinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Word64AddSub128BinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word64_mul_wide_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex {
        let og_index =
            ReduceWord64MulWideContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWord64MulWideContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<Word64MulWideOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_deopt_on_overflow_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        let og_index = ReduceWordBinopDeoptOnOverflowContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<AssemblerAssertTypesReducer, List1, AssertTypesReducer, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>, EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, AssemblerAssertTypesReducer, UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>, TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>, GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>(&mut ReduceWordBinopDeoptOnOverflowContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(this as *mut AssemblerOpInterfaceAssertTypesReducer), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WordBinopDeoptOnOverflowOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_binop_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        let og_index =
            ReduceWordBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index_2::<
                AssertTypesReducer,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                AssemblerAssertTypesReducer,
            >(
                &mut ReduceWordBinopContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WordBinopOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_input_graph_operation_word_unary_op(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex {
        let og_index =
            ReduceWordUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::reduce_input_graph_op_index::<
                AssemblerAssertTypesReducer,
                List1,
                AssertTypesReducer,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                EmitProjectionReducer<
                    ValueNumberingReducer<TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>>,
                >,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                AssemblerAssertTypesReducer,
                UniformReducerAdapter<AssemblerOpInterfaceAssertTypesReducer>,
                TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer>,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                &mut ReduceWordUnaryContinuation::<AssemblerOpInterfaceAssertTypesReducer>::new(
                    this as *mut AssemblerOpInterfaceAssertTypesReducer,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if matches!((*this).args.output_graph_typing, OutputGraphTyping::None) {
            return og_index;
        }
        if !can_be_typed::<WordUnaryOp>(operation) {
            return og_index;
        }
        let ig_type = Self::get_input_graph_type(this, ig_index);
        if !Type::is_invalid(&raw const ig_type) {
            let og_type = Self::get_type(this, og_index);
            // If the type we have from the input graph is more precise, we keep it.
            if Type::is_invalid(&raw const og_type)
                || (Type::is_subtype_of(&raw const ig_type, &raw const og_type)
                    && !Type::is_subtype_of(&raw const og_type, &raw const ig_type))
            {
                Self::refine_type_from_input_graph(this, og_index, &raw const og_type, &raw const ig_type);
            }
        }
        og_index
    }

    #[inline]
    pub unsafe fn reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex {
        let index =
            ReducerBase::<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>::reduce_pending_loop_phi_2::<
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, first, rep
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
        let index =
            ReducerBase::<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>::reduce_phi_2::<
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>, inputs, rep
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let mut type_ = Type::none();
        for input in rt::values(inputs.begin(), inputs.end()) {
            type_ = Type::least_upper_bound(
                &raw const type_,
                &Self::get_type(this, input),
                AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
            );
        }
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_constant(this: *mut Self, kind: ConstantOpKind, value: ConstantOpStorage) -> OpIndex {
        let index = GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_constant_2::<
            ConstantOpStorage,
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, kind, value);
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
    ) -> V<Word32> {
        let index =
            GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_comparison_2::<
                Any,
                RegisterRepresentation,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, left, right, kind, rep
            );
        if !Self::needs_typing(this, index) {
            return V::from_op_index(index);
        }
        let type_ = Typer::type_comparison(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
            rep,
            kind,
            AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        V::from_op_index(index)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, input: V<Any>, idx: u16, rep: RegisterRepresentation) -> V<Any> {
        let index = V::<Any>::from_op_index(
            GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_projection_args::<
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, input, idx, rep),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_projection(&Self::get_type(this, input.base), idx);
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        let index = V::<Word>::from_op_index(
            GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_word_binop_args::<
                Word,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, left, right, kind, rep
            ),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_word_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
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
        left: V<Word>,
        right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> OpIndex {
        let index =
            GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_overflow_checked_binop_args::<
                Word,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, left, right, kind, rep
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_overflow_checked_binop(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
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
        left: V<Float>,
        right: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        let index = V::<Float>::from_op_index(
            GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_float_binop_args::<
                Float,
                GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            >(
                this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, left, right, kind, rep
            ),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_float_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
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
        let input_type = Self::get_type(this, input);
        if Type::is_subtype_of(&raw const input_type, &raw const type_) {
            let index =
                GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_check_turboshaft_type_of::<
                    GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
                >(
                    this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>, input, rep, type_, true
                );
            return index;
        }
        if successful {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                v8_fatal(
                    c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                    rt::va!(
                        string::c_str({
                            Type::to_string(t.p(), &raw const type_);
                            t.live()
                        }),
                        input.id(),
                        string::c_str({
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
        let index = GraphEmitter::<StackBottom<AssemblerAssertTypesReducer, List1>>::reduce_check_turboshaft_type_of::<
            GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
        >(
            this as *mut GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>,
            input,
            rep,
            type_,
            successful,
        );
        index
    }

    #[inline]
    pub unsafe fn remove_last(this: *mut Self, index_of_last_operation: OpIndex) {
        if (*GrowingOpIndexSidetable::<optional<SnapshotTableKey<Type, NoKeyData>>>::index_mut(
            &raw mut (*this).op_to_key_mapping,
            index_of_last_operation,
        ))
        .to_bool()
        {
            let a = NULLOPT;
            optional::<SnapshotTableKey<Type, NoKeyData>>::assign(
                GrowingOpIndexSidetable::<optional<SnapshotTableKey<Type, NoKeyData>>>::index_mut(
                    &raw mut (*this).op_to_key_mapping,
                    index_of_last_operation,
                ),
                a,
            );
            *GrowingOpIndexSidetable::<Type>::index_mut((*this).output_graph_types, index_of_last_operation) =
                Type::invalid();
        }
        ReducerBase::<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>::remove_last(
            this as *mut ReducerBase<GraphEmitter<StackBottom<AssemblerAssertTypesReducer, List1>>>,
            index_of_last_operation,
        );
    }

    #[inline]
    pub unsafe fn refine_type_from_input_graph(
        this: *mut Self,
        index: OpIndex,
        og_type: *const Type,
        ig_type: *const Type,
    ) {
        // Refinement should happen when we just lowered the corresponding
        // operation, so we should be at the point where the operation is defined
        // (e.g. not in a refinement after a branch). So the current block must
        // contain the operation.
        Self::refine_operation_type(
            this,
            AssemblerAssertTypesReducer::current_block(Self::asm(this)),
            index,
            ig_type,
            b'I' as i8,
        );
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type {
        let type_ = Self::get_type_or_invalid(this, index);
        if Type::is_invalid(&raw const type_) {
            let op =
                Graph::get_mut(AssemblerAssertTypesReducer::output_graph(Self::asm(this)), index) as *const Operation;
            if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(op) {
                return Self::get_tuple_type::<AssemblerAssertTypesReducer>(this, Operation::cast::<MakeTupleOp>(op));
            } else {
                return Typer::type_for_representation_vector(
                    Operation::outputs_rep(op),
                    AssemblerAssertTypesReducer::graph_zone(Self::asm(this)),
                );
            }
        }
        type_
    }
}

impl TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> {
    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerTypedOptimizationsReducer
    }

    #[inline]
    pub unsafe fn reduce_operation_branch(
        this: *mut Self,
        args: V<Word32>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = ReduceBranchContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<V<Word32>, AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(args, args_2, args_3, args_4);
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
    pub unsafe fn reduce_operation_call_emit_projection_reducer(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: Vector<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        let index = ReduceCallContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<Vector<OpIndex>, AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(args, args_2, args_3, args_4, args_5);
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
        let index = ReduceCatchBlockBeginContinuation::<
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
        >::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>)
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
        let index = ReduceFastApiCallContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<OpIndex, Vector<OpIndex>, AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(args, args_2, args_3, args_4, args_5, args_6);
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
        args_6: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceGenericBinopContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<OpIndex, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5, args_6);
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceGenericUnopContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<OpIndex, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5);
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
        let index = ReduceGotoContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce_2::<AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(args, args_2);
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
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceLoadDictionaryFieldContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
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
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceStringLocaleCompareIntlContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(args, args_2, args_3, args_4, args_5, args_6, args_7);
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceStringToCaseIntlContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<OpIndex, OpIndex, OpIndex, OpIndex, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5);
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
        args: V<Word32>,
        args_2: Vector<SwitchOpCase>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        let index = ReduceSwitchContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<V<Word32>, AssemblerOpInterfaceTypedOptimizationsReducer, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), ()>(args, args_2, args_3, args_4);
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
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        let index = ReduceToNumberOrNumericContinuation::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::new(this as *mut EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>).reduce::<OpIndex, UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>, (), (), ()>(args, args_2, args_3, args_4, args_5);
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
        let index =
            UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_pending_loop_phi::<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                (),
                (),
                (),
            >(this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, first, rep);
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
        let index = UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_phi::<
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            (),
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, inputs, rep
        );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let mut type_ = Type::none();
        for input in rt::values(inputs.begin(), inputs.end()) {
            type_ = Type::least_upper_bound(
                &raw const type_,
                &Self::get_type(this, input),
                AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
            );
        }
        Self::set_type(this, index, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_constant(this: *mut Self, kind: ConstantOpKind, value: ConstantOpStorage) -> OpIndex {
        let index = UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_constant::<
            ConstantOpStorage,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, kind, value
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
    ) -> V<Word32> {
        let index = UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_comparison::<
            V<Any>,
            RegisterRepresentation,
            EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
            (),
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
            left,
            right,
            kind,
            rep,
        );
        if !Self::needs_typing(this, index) {
            return V::from_op_index(index);
        }
        let type_ = Typer::type_comparison(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
            rep,
            kind,
            AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
        );
        Self::set_type(this, index, &raw const type_, false);
        V::from_op_index(index)
    }

    #[inline]
    pub unsafe fn reduce_projection(this: *mut Self, input: V<Any>, idx: u16, rep: RegisterRepresentation) -> V<Any> {
        let index = V::<Any>::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_projection::<
                V<Any>,
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>, input, idx, rep
            ),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_projection(&Self::get_type(this, input.base), idx);
        Self::set_type(this, index.base, &raw const type_, false);
        index
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        let index = V::<Word>::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_word_binop::<
                V<Word>,
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
                left,
                right,
                kind,
                rep,
            ),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_word_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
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
        left: V<Word>,
        right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> OpIndex {
        let index =
            UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_overflow_checked_binop::<
                V<Word>,
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
                left,
                right,
                kind,
                rep,
            );
        if !Self::needs_typing(this, index) {
            return index;
        }
        let type_ = Typer::type_overflow_checked_binop(
            &Self::get_type(this, left.base),
            &Self::get_type(this, right.base),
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
        left: V<Float>,
        right: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        let index = V::<Float>::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_float_binop::<
                V<Float>,
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
                left,
                right,
                kind,
                rep,
            ),
        );
        if !Self::needs_typing(this, index.base) {
            return index;
        }
        let type_ = Typer::type_float_binop(
            Self::get_type(this, left.base),
            Self::get_type(this, right.base),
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
        let input_type = Self::get_type(this, input);
        if Type::is_subtype_of(&raw const input_type, &raw const type_) {
            let index =
                UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_check_turboshaft_type_of::<
                    EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    (),
                    (),
                >(
                    this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
                    input,
                    rep,
                    type_,
                    true,
                );
            return index;
        }
        if successful {
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                v8_fatal(
                    c"Checking type %s of operation %d:%s failed after it passed in a previous phase".as_ptr(),
                    rt::va!(
                        string::c_str({
                            Type::to_string(t.p(), &raw const type_);
                            t.live()
                        }),
                        input.id(),
                        string::c_str({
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
            UniformReducerAdapter::<AssemblerOpInterfaceTypedOptimizationsReducer>::reduce_check_turboshaft_type_of::<
                EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>,
                (),
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceTypedOptimizationsReducer>,
                input,
                rep,
                type_,
                successful,
            );
        index
    }

    #[inline]
    pub unsafe fn refine_type_from_input_graph(
        this: *mut Self,
        index: OpIndex,
        og_type: *const Type,
        ig_type: *const Type,
    ) {
        // Refinement should happen when we just lowered the corresponding
        // operation, so we should be at the point where the operation is defined
        // (e.g. not in a refinement after a branch). So the current block must
        // contain the operation.
        Self::refine_operation_type(
            this,
            AssemblerTypedOptimizationsReducer::current_block(Self::asm(this)),
            index,
            ig_type,
            b'I' as i8,
        );
    }

    #[inline]
    pub unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type {
        let type_ = Self::get_type_or_invalid(this, index);
        if Type::is_invalid(&raw const type_) {
            let op = Graph::get_mut(AssemblerTypedOptimizationsReducer::output_graph(Self::asm(this)), index)
                as *const Operation;
            if Operation::is::<{ OperationT::<MakeTupleOp>::OPCODE as u8 }>(op) {
                return Self::get_tuple_type::<AssemblerTypedOptimizationsReducer>(
                    this,
                    Operation::cast::<MakeTupleOp>(op),
                );
            } else {
                return Typer::type_for_representation_vector(
                    Operation::outputs_rep(op),
                    AssemblerTypedOptimizationsReducer::graph_zone(Self::asm(this)),
                );
            }
        }
        type_
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnalyzeClosure<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
}

impl<Next: Copy> AnalyzeClosure<Next> {
    #[inline]
    pub unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        let type_ = *GrowingOpIndexSidetable::<Type>::index_mut(&raw mut (*(*this).this_).input_graph_types, index);
        if !Type::is_invalid(&raw const type_) && !Type::is_none(&raw const type_) {
            Type::print_to(&raw const type_, stream);
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next> {
    pub this_: *mut TypeInferenceReducer<Next>,
}

impl<Next: Copy> TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next> {
    #[inline]
    pub unsafe fn call(this: *const Self, index: OpIndex) -> Type
    where
        TypeInferenceReducer<Next>: GetType,
    {
        <TypeInferenceReducer<Next> as GetType>::get_type((*this).this_, index)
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

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as Asm<AssemblerAssertTypesReducer>: asm(this: *mut Self) -> *mut AssemblerAssertTypesReducer = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::asm);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as Asm<AssemblerTypedOptimizationsReducer>: asm(this: *mut Self) -> *mut AssemblerTypedOptimizationsReducer = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::asm);

pub trait Asm<T>: Sized {
    unsafe fn asm(this: *mut Self) -> *mut T;
}

impl<Next: Copy, T: Copy> Construct<T, (), (), (), (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    Next: Construct<(), (), (), (), (), (), (), (), (), ()>,
    T: GraphZone + InputGraph + OutputGraph + PhaseZone + ModifiableInputGraph,
    Self: Asm<T>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TypeInferenceReducer::<Next>::construct::<T>(this) }
}

impl<Next: Copy, T: Copy> Analyze<T> for TypeInferenceReducer<Next>
where
    T: InputGraph,
    Self: Asm<T>,
    __policy_func_4: ConstructPrintTurboshaftGraphForTurbolizerClosure<AnalyzeClosure<Next>>,
{
    #[inline(always)]
    unsafe fn analyze(this: *mut Self) { TypeInferenceReducer::<Next>::analyze::<T>(this) }
}

impl<Next: Copy> CallWithStream<*mut ostream, *const Graph, OpIndex, bool> for AnalyzeClosure<Next> {
    #[inline(always)]
    unsafe fn call(this: *const Self, stream: *mut ostream, graph: *const Graph, index: OpIndex) -> bool {
        AnalyzeClosure::<Next>::call(this, stream, graph, index)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsOpIndex_2<OpIndex, ReduceAbortCSADcheckContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceAbortCsaDcheck<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_abort_csa_dcheck::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsWord64<OpIndex, ReduceAllocateContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceAllocate<OpIndex, V, (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsOpIndexSharedFlag<OpIndex, ReduceAnyConvertExternContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceAnyConvertExtern<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: SharedFlag, args_3: bool) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_any_convert_extern::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsArgumentsLengthOpKind<ReduceArgumentsLengthContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceArgumentsLength<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ArgumentsLengthOpKind, args_2: i32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_arguments_length::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith8ArgsOptionalOpIndexOpIndex<
        OpIndex,
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        ReduceArrayAtomicRMWContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceArrayAtomicRmw<OpIndex, OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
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
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_array_atomic_rmw::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith6ArgsOpIndexOpIndex<OpIndex, OpIndex, ReduceArrayGetContinuation<Next>, T, U, V, (), (), ()>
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
        args_6: SharedFlag,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_array_get::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexCheckForNull<
        OpIndex,
        OptionalOpIndex,
        ReduceArrayLengthContinuation<Next>,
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
    U: ReduceArrayLength<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_array_length::<T, U, V>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith8Args<OpIndex, OpIndex, OpIndex, ReduceArraySetContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceArraySet<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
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
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexValueType<
        OpIndex,
        OptionalOpIndex,
        ReduceAssertNotNullContinuation<Next>,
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
    U: ReduceAssertNotNull<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsHeapObject<OpIndex, ReduceAssumeMapContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceAssumeMap<OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ZoneCompactSet<MapRef>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_assume_map::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith9Args<OpIndex, OpIndex, OptionalOpIndex, ReduceAtomicRMWContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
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
        TypeInferenceReducer::<Next>::reduce_operation_atomic_rmw::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith8ArgsOptionalOpIndex<
        OpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        ReduceAtomicWord32PairContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceAtomicWord32PairWithArgs<
            OpIndex,
            OptionalOpIndex,
            OptionalOpIndex,
            V,
            (),
            (),
            (),
            (),
            (),
            W,
            (),
            (),
            (),
            (),
        >,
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
        TypeInferenceReducer::<Next>::reduce_operation_atomic_word32_pair::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4ArgsBigint<OpIndex, OpIndex, ReduceBigIntBinopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceBigintBinop<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsBigint<OpIndex, ReduceBigIntComparisonContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceBigintComparison<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsBigint<OpIndex, ReduceBigIntUnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceBigintUnary<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: BigIntUnaryOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_bigint_unary::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndex<OpIndex, ReduceBitcastWord32PairToFloat64Continuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceBitcastWord32PairToFloat64<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_bitcast_word32_pair_to_float64::<T, U, V, W>(this, args, args_2)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith4ArgsOpIndexBlock<V<Word32>, ReduceBranchContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_branch);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith5ArgsCallTarget<ConstVector<OpIndex>, ReduceCallContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: V<CallTarget>, args_2: OptionalV<LazyFrameState>, args_3: ConstVector<OpIndex>, args_4: *const TSCallDescriptor, args_5: OpEffects) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_call);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith5ArgsCallTarget<Vector<OpIndex>, ReduceCallContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: V<CallTarget>, args_2: OptionalV<LazyFrameState>, args_3: Vector<OpIndex>, args_4: *const TSCallDescriptor, args_5: OpEffects) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_call_2);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperation_19<ReduceCatchBlockBeginContinuation<AssemblerOpInterfaceAssertTypesReducer>>: reduce_operation(this: *mut Self) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_catch_block_begin);

impl<Ts0: Copy, Ts3: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5Args<Ts0, Ts3, Ts3, ReduceChangeContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceChange<Ts0, Ts3, Ts3, V, (), (), (), (), (), (), ()>,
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
    ReduceOperationWith5ArgsEagerFrameState<
        OpIndex,
        OpIndex,
        ReduceChangeOrDeoptContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceChangeOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsOpIndex_2<
        OpIndex,
        OpIndex,
        ReduceCheckEqualsInternalizedStringContinuation<Next>,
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
    U: ReduceCheckEqualsInternalizedString<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_equals_internalized_string::<T, U, V>(
            this, args, args_2, args_3,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith7ArgsHeapObject<OpIndex, OpIndex, ReduceCheckHomomorphicContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceCheckHomomorphic<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsObjectNodeType<OpIndex, ReduceCheckMaglevTypeContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceCheckMaglevType<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: NodeType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_maglev_type::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith6ArgsHeapObject<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        ReduceCheckMapsContinuation<Next>,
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
    U: ReduceCheckMaps<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_check_maps::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexFeedbackCell<
        OpIndex,
        OpIndex,
        ReduceCheckedClosureContinuation<Next>,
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
    U: ReduceCheckedClosure<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy> ReduceOperationWithArgsStr<ReduceCommentContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceComment<V, (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: *const i8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_comment::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexOptionalOpIndex<
        OpIndex,
        OptionalOpIndex,
        ReduceCompareMapsContinuation<Next>,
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
    U: ReduceCompareMaps<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsObjectConvertOpKind<OpIndex, ReduceConvertContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceConvert<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndexConvertReceiverMode<
        OpIndex,
        OpIndex,
        OpIndex,
        ReduceConvertJSPrimitiveToObjectContinuation<Next>,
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
    U: ReduceConvertJsPrimitiveToObject<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsJsPrimitive<
        OpIndex,
        ReduceConvertJSPrimitiveToUntaggedContinuation<Next>,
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
    U: ReduceConvertJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith6ArgsObject<
        OpIndex,
        OpIndex,
        ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation<Next>,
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
    U: ReduceConvertJsPrimitiveToUntaggedOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith5ArgsJsPrimitiveKind<
        OpIndex,
        ReduceConvertUntaggedToJSPrimitiveContinuation<Next>,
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
    U: ReduceConvertUntaggedToJsPrimitive<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith5ArgsWord<OpIndex, OpIndex, ReduceConvertWordToSmiOrDeoptContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceConvertWordToSmiOrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy> ReduceOperation_7<ReduceDeadContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceDead<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_dead::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> ReduceOperation_3<ReduceDebugBreakContinuation<Next>, T, U, V, (), (), ()>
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
    ReduceOperationWith3ArgsOpIndexOptionalOpIndexRegisterRepresentation<
        ReduceDebugPrintContinuation<Next>,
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
    U: ReduceDebugPrint<V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsEagerFrameState<OpIndex, ReduceDeoptimizeContinuation<Next>, T, U, V, (), ()>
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
    ReduceOperationWith4ArgsWord32<OpIndex, OpIndex, ReduceDeoptimizeIfContinuation<Next>, T, U, V, (), (), ()>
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
    ReduceOperationWith2ArgsOpIndexDoubleArrayMinMaxOpKind<
        OpIndex,
        ReduceDoubleArrayMinMaxContinuation<Next>,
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
    U: ReduceDoubleArrayMinMax<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: DoubleArrayMinMaxOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_double_array_min_max::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsObject<OpIndex, ReduceEnsureWritableFastElementsContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceEnsureWritableFastElements<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_ensure_writable_fast_elements::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexBool<OpIndex, ReduceExternConvertAnyContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceExternConvertAny<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: bool) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_extern_convert_any::<T, U, V>(this, args, args_2)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith6ArgsLazyFrameState<OpIndex, Vector<OpIndex>, ReduceFastApiCallContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: V<LazyFrameState>, args_2: OpIndex, args_3: V<Context>, args_4: Vector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_fast_api_call);

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsObject<OpIndex, ReduceFindOrderedHashEntryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceFindOrderedHashEntry<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsFloat64<OpIndex, ReduceFloat64SameValueContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceFloat64SameValue<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_float64_same_value::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsNumericKind<OpIndex, ReduceFloatIsContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFloatIs<OpIndex, V, (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3Args<OpIndex, ReduceFloatUnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceFloatUnary<OpIndex, V, (), (), (), (), (), (), ()>,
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
    ReduceOperationWithArgsFrameConstantOpKind<ReduceFrameConstantContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceFrameConstant<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: FrameConstantOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_frame_constant::<T, U, V>(this, args)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Ts0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexVectorVector<Ts0, ReduceFrameStateContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceFrameState<Ts0, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: bool, args_3: *const FrameStateData) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation::<Ts0, T, U, V>(this, args, args_2, args_3)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith6ArgsObjectObject<OpIndex, OpIndex, OpIndex, ReduceGenericBinopContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: GenericBinopOpKind, args_6: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_generic_binop);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith5ArgsObjectLazyFrameState<OpIndex, OpIndex, OpIndex, ReduceGenericUnopContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: GenericUnopOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_generic_unop);

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_5<ReduceGetContinuationPreservedEmbedderDataContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceGetContinuationPreservedEmbedderData<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_get_continuation_preserved_embedder_data::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexWasmGlobal<OpIndex, ReduceGlobalGetContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceGlobalGet<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: *const WasmGlobal) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_global_get::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexWasmGlobal<OpIndex, OpIndex, ReduceGlobalSetContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceGlobalSet<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const WasmGlobal) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_global_set::<T, U, V>(this, args, args_2, args_3)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith2ArgsBlock<ReduceGotoContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_goto);

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexValueType_2<OpIndex, ReduceIsNullContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceIsNull<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_is_null::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndexRootIndex<OpIndex, ReduceIsRootConstantContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceIsRootConstant<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: RootIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_is_root_constant::<T, U, V, W>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsContext<OpIndex, OptionalOpIndex, ReduceJSStackCheckContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceJsStackCheckWithArgs<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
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

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy> ReduceOperationWith7Args<ReduceLoadContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceLoadWithArgs<V, (), (), (), (), (), (), (), ()>,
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
        TypeInferenceReducer::<Next>::reduce_operation_load::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsObject<
        OpIndex,
        OpIndex,
        OpIndex,
        ReduceLoadDataViewElementContinuation<Next>,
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
    U: ReduceLoadDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith9ArgsJsReceiver<OpIndex, OpIndex, OpIndex, OpIndex, ReduceLoadDictionaryFieldContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_load_dictionary_field);

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsWord32<
        OpIndex,
        CppHeapPointerTagRange,
        ReduceLoadExternalPointerContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: ReduceLoadExternalPointer<OpIndex, CppHeapPointerTagRange, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: CppHeapPointerTagRange) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_external_pointer::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsObjectWord32<
        OpIndex,
        OpIndex,
        ReduceLoadFieldByIndexContinuation<Next>,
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
    U: ReduceLoadFieldByIndex<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_field_by_index::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsWord64<OpIndex, ReduceLoadMessageContinuation<Next>, T, U, V, (), (), ()>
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
    ReduceOperation<ReduceLoadRootRegisterContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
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
    ReduceOperationWith2ArgsOpIndex_2<OpIndex, OpIndex, ReduceLoadStackArgumentContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceLoadStackArgument<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_stack_argument::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_4<ReduceLoadStackPointerContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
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
    ReduceOperationWith5ArgsOpIndexLoadOpKind<
        OpIndex,
        OpIndex,
        ReduceLoadTrustedPointerContinuation<Next>,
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
    U: ReduceLoadTrustedPointer<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOpKind,
        args_4: CppHeapPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_load_trusted_pointer::<T, U, V>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsOpIndexObject<
        OpIndex,
        OpIndex,
        ReduceLoadTypedElementContinuation<Next>,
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
    U: ReduceLoadTypedElement<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_6<ReduceMajorGCForCompilerTestingContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceMajorGcForCompilerTesting<OpIndex, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_major_gc_for_compiler_testing::<T, U, V>(this)
    }
}

impl<Ts0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgs<Ts0, ReduceMakeTupleContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceMakeTuple<Ts0, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_make_tuple::<Ts0, T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith7ArgsObject<
        OpIndex,
        OpIndex,
        OpIndex,
        ReduceMaybeGrowFastElementsContinuation<Next>,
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
    U: ReduceMaybeGrowFastElements<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWithArgsAtomicMemoryOrder<ReduceMemoryBarrierContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceMemoryBarrier<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_memory_barrier::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndex_4<ReduceMemoryCopyContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceMemoryCopy<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_memory_copy::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndex_3<ReduceMemoryFillContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceMemoryFill<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_memory_fill::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsSmiCreateArgumentsType<
        OpIndex,
        ReduceNewArgumentsElementsContinuation<Next>,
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
    U: ReduceNewArgumentsElements<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: CreateArgumentsType, args_3: i32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_new_arguments_elements::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsWord64NewArrayOpKind<OpIndex, ReduceNewArrayContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceNewArray<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsWord32<OpIndex, OpIndex, ReduceNewConsStringContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceNewConsString<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_new_cons_string::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsValueType<ReduceNullContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
where
    T: ReduceNull<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: ValueType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_null::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsObjectObjectIsOpKind<OpIndex, ReduceObjectIsContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceObjectIs<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsOpIndexNumericKind<
        OpIndex,
        ReduceObjectIsNumericValueContinuation<Next>,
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
    U: ReduceObjectIsNumericValue<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWithArgsI32<ReduceOsrValueContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceOsrValue<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_osr_value::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexOverflowCheckedUnaryOpKind<
        OpIndex,
        ReduceOverflowCheckedUnaryContinuation<Next>,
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
    U: ReduceOverflowCheckedUnary<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsI32RegisterRepresentation<ReduceParameterContinuation<Next>, T, U, V, (), (), ()>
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy> ReduceOperation_8<ReducePauseContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReducePause<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_pause::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexFeedbackSource<OpIndex, ReducePrepareForLoopContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReducePrepareForLoop<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_prepare_for_loop::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsObjectEagerFrameState<
        OpIndex,
        OpIndex,
        ReduceProcessWasmArgumentContinuation<Next>,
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
    U: ReduceProcessWasmArgument<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_process_wasm_argument::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsObject<OpIndex, ReduceRetainContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceRetain<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_retain::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsWord32OpIndex<OpIndex, Vector<OpIndex>, ReduceReturnContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceReturn<OpIndex, Vector<OpIndex>, V, (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Vector<OpIndex>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_return::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsRootIndex<ReduceRootConstantContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceRootConstant<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: RootIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_root_constant::<T, U, V>(this, args)
    }
}

impl<Ts0: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsFixedArray<Ts0, ReduceRttCanonContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceRttCanon<Ts0, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: Ts0, args_2: ModuleTypeIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_rtt_canon::<Ts0, T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsAbortReason<ReduceRuntimeAbortContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceRuntimeAbort<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: AbortReason) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_runtime_abort::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexSameValueOpMode<OpIndex, ReduceSameValueContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSameValue<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: SameValueOpMode) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_same_value::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith6Args<OpIndex, OpIndex, OpIndex, ReduceSelectContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSelect<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWithArgsObject_2<
        OpIndex,
        ReduceSetContinuationPreservedEmbedderDataContinuation<Next>,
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWithArgsOpIndex<OpIndex, ReduceSetStackPointerContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSetStackPointer<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_set_stack_pointer::<T, U, V, W>(this, args)
    }
}

impl<Ts0: Copy, Ts1: Copy, Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4ArgsWordWord32<Ts0, Ts1, ReduceShiftContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceShift<Ts0, Ts1, V, (), (), (), (), (), (), ()>,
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexSimd128BinopOpKind<OpIndex, ReduceSimd128BinopContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Binop<OpIndex, V, (), (), (), W, (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128BinopOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_binop::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsU8<array<u8, 16>, ReduceSimd128ConstantContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd128Constant<array<u8, 16>, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: array<u8, 16>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_constant::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexSimd128ExtractLaneOpKind<
        OpIndex,
        ReduceSimd128ExtractLaneContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128ExtractLane<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOpKind,
        args_3: u8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_extract_lane::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith8ArgsSimd128LaneMemoryOpMode<
        OpIndex,
        OpIndex,
        ReduceSimd128LaneMemoryContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128LaneMemory<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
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
        TypeInferenceReducer::<Next>::reduce_operation_simd128_lane_memory::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4ArgsOpIndexOpIndexLoadOpKind<
        ReduceSimd128LoadPairDeinterleaveContinuation<Next>,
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
    U: ReduceSimd128LoadPairDeinterleave<V, (), (), (), (), (), (), (), ()>,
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

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind<
        OpIndex,
        ReduceSimd128LoadTransformContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128LoadTransform<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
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
        TypeInferenceReducer::<Next>::reduce_operation_simd128_load_transform::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsOpIndexSimd128ReplaceLaneOpKind<
        ReduceSimd128MoveLaneContinuation<Next>,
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
    U: ReduceSimd128MoveLane<V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsOpIndexSimd128ReduceOpKind<ReduceSimd128ReduceContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128Reduce<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128ReduceOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_reduce::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith4ArgsOpIndexOpIndex<
        OpIndex,
        OpIndex,
        ReduceSimd128ReplaceLaneContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128ReplaceLane<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOpKind,
        args_4: u8,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_replace_lane::<T, U, V, W>(
            this, args, args_2, args_3, args_4,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsOpIndexSimd128ShiftOpKind<
        OpIndex,
        OpIndex,
        ReduceSimd128ShiftContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128Shift<OpIndex, OpIndex, V, (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd128ShiftOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_shift::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith4ArgsOpIndexOpIndexSimd128ShuffleOpKind<
        OpIndex,
        array<u8, 16>,
        ReduceSimd128ShuffleContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128Shuffle<OpIndex, array<u8, 16>, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShuffleOpKind,
        args_4: array<u8, 16>,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_shuffle::<T, U, V, W>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexSimd128SplatOpKind<
        OpIndex,
        ReduceSimd128SplatContinuation<Next>,
        T,
        U,
        V,
        (),
        (),
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128Splat<OpIndex, V, (), (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128SplatOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_splat::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndex<OpIndex, ReduceSimd128TernaryContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128Ternary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_ternary::<T, U, V, W>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndexSimd128TestOpKind<OpIndex, ReduceSimd128TestContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128Test<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128TestOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_test::<T, U, V, W>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndexSimd128UnaryOpKind<OpIndex, ReduceSimd128UnaryContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd128Unary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd128UnaryOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd128_unary::<T, U, V, W>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexSimd256BinopOpKind<OpIndex, ReduceSimd256BinopContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Binop<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256BinopOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_binop::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsU8_2<array<u8, 32>, ReduceSimd256ConstantContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceSimd256Constant<array<u8, 32>, V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: array<u8, 32>) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_constant::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndexU8<OpIndex, ReduceSimd256Extract128LaneContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Extract128Lane<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_extract128_lane::<T, U, V, W>(this, args, args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith5ArgsOpIndexLoadOpKindTransformKind_2<
        OpIndex,
        ReduceSimd256LoadTransformContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256LoadTransform<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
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
        TypeInferenceReducer::<Next>::reduce_operation_simd256_load_transform::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexSimd256ShiftOpKind<
        OpIndex,
        OpIndex,
        ReduceSimd256ShiftContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Shift<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: Simd256ShiftOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_shift::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndexU8_2<OpIndex, ReduceSimd256ShufdContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Shufd<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_shufd::<T, U, V, W>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexU8<OpIndex, ReduceSimd256ShufpsContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Shufps<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: u8) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_shufps::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexSimd256SplatOpKind<ReduceSimd256SplatContinuation<Next>, T, U, V, (), (), ()>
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith4ArgsOpIndexOpIndexOpIndexSimd256TernaryOpKind<
        OpIndex,
        ReduceSimd256TernaryContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Ternary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd256TernaryOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_ternary::<T, U, V, W>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndexSimd256UnaryOpKind<OpIndex, ReduceSimd256UnaryContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Unary<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: Simd256UnaryOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_unary::<T, U, V, W>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexSimd256UnpackOpKind<
        OpIndex,
        ReduceSimd256UnpackContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimd256Unpack<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd256UnpackOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd256_unpack::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndex_4<OpIndex, ReduceSimdPack128To256Continuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceSimdPack128To256<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_simd_pack128_to256::<T, U, V, W>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith2ArgsOpIndexStackCheckKind<
        OpIndex,
        ReduceStackPointerGreaterThanContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStackPointerGreaterThan<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_stack_pointer_greater_than::<T, U, V, W>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsI32<ReduceStackSlotContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStackSlot<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_stack_slot::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsWord32Str<OpIndex, ReduceStaticAssertContinuation<Next>, T, U, V, (), (), ()>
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
    ReduceOperationWith11Args<ReduceStoreContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
where
    T: ReduceStoreWithArgs<V, (), (), (), (), (), (), ()>,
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
    ReduceOperationWith6ArgsObjectWord64<
        OpIndex,
        OpIndex,
        OpIndex,
        ReduceStoreDataViewElementContinuation<Next>,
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
    U: ReduceStoreDataViewElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsWord64<OpIndex, OpIndex, ReduceStoreMessageContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStoreMessage<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_store_message::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith6ArgsOpIndex<OpIndex, OpIndex, ReduceStoreTypedElementContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWithArgsOpIndex_3<OpIndex, ReduceStringAsWtf16Continuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringAsWtf16<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_as_wtf16::<T, U, V, W>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsString<OpIndex, OpIndex, ReduceStringAtContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringAt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: StringAtOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_at::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsStringString<OpIndex, ReduceStringComparisonContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringComparison<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsSmi<OpIndex, OpIndex, ReduceStringConcatContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringConcat<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_concat::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndex_3<
        OpIndex,
        OpIndex,
        ReduceStringFromCodePointAtContinuation<Next>,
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
    U: ReduceStringFromCodePointAt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_from_code_point_at::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsStringStringSmi<
        OpIndex,
        OpIndex,
        ReduceStringIndexOfContinuation<Next>,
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
    U: ReduceStringIndexOf<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_index_of::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsString<OpIndex, ReduceStringLengthContinuation<Next>, T, U, V, (), (), ()>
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

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith7ArgsJsFunction<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, ReduceStringLocaleCompareIntlContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: OpIndex, args_7: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_string_locale_compare_intl);

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsString<OpIndex, ReduceStringOrOddballStrictEqualContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringOrOddballStrictEqual<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_or_oddball_strict_equal::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWithArgsOpIndex_4<OpIndex, ReduceStringPrepareForGetCodeUnitContinuation<Next>, T, U, V, W, ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringPrepareForGetCodeUnit<OpIndex, V, (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_prepare_for_get_code_unit::<T, U, V, W>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsStringWord32_2<OpIndex, OpIndex, ReduceStringSliceContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringSlice<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_slice::<T, U, V>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith3ArgsStringWord32<OpIndex, OpIndex, ReduceStringSubstringContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStringSubstring<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_string_substring::<T, U, V>(this, args, args_2, args_3)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind<OpIndex, OpIndex, OpIndex, ReduceStringToCaseIntlContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_string_to_case_intl);

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith9ArgsOptionalOpIndex<
        OpIndex,
        OpIndex,
        OptionalOpIndex,
        ReduceStructAtomicRMWContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStructAtomicRmw<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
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
        TypeInferenceReducer::<Next>::reduce_operation_struct_atomic_rmw::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith8ArgsOptionalOpIndexStructType<
        OpIndex,
        OptionalOpIndex,
        ReduceStructGetContinuation<Next>,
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
    U: ReduceStructGet<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith10Args<OpIndex, OpIndex, OptionalOpIndex, ReduceStructSetContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceStructSet<OpIndex, OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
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

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith4ArgsWord32SwitchOpCase<V<Word32>, ReduceSwitchContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_switch);

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4Args<OpIndex, ReduceTaggedBitcastContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceTaggedBitcast<OpIndex, V, (), (), (), (), (), (), (), ()>,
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexVector<OpIndex, Vector<OpIndex>, ReduceTailCallContinuation<Next>, T, U, V, W, ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceTailCall<OpIndex, Vector<OpIndex>, V, (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: Vector<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_tail_call::<T, U, V, W>(this, args, args_2, args_3)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReduceOperationWith5ArgsObjectLazyFrameStateObjectConversion<OpIndex, OpIndex, OpIndex, ReduceToNumberOrNumericContinuation<AssemblerOpInterfaceAssertTypesReducer>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ObjectConversion, args_5: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_operation_to_number_or_numeric);

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith6ArgsJsArray<
        OpIndex,
        OpIndex,
        OpIndex,
        ReduceTransitionAndStoreArrayElementContinuation<Next>,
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
    U: ReduceTransitionAndStoreArrayElement<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith2ArgsOpIndexElementsTransition<
        OpIndex,
        ReduceTransitionElementsKindContinuation<Next>,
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
    U: ReduceTransitionElementsKind<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsTransition) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_transition_elements_kind::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4ArgsHeapObject<
        OpIndex,
        OpIndex,
        OpIndex,
        ReduceTransitionElementsKindOrCheckMapContinuation<Next>,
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
    U: ReduceTransitionElementsKindOrCheckMap<OpIndex, OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith4ArgsOpIndexOptionalOpIndex<
        OpIndex,
        OptionalOpIndex,
        ReduceTrapIfContinuation<Next>,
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
    U: ReduceTrapIf<OpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsJsPrimitive_2<
        OpIndex,
        ReduceTruncateJSPrimitiveToUntaggedContinuation<Next>,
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
    U: ReduceTruncateJsPrimitiveToUntagged<OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith4ArgsJsPrimitive<
        OpIndex,
        OpIndex,
        ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation<Next>,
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
    U: ReduceTruncateJsPrimitiveToWord32OrDeopt<OpIndex, OpIndex, V, (), (), (), (), (), (), (), (), ()>,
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith4ArgsOpIndex<OpIndex, ReduceTryChangeContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceTryChange<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: TryChangeOpKind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_try_change::<T, U, V, W>(this, args, args_2, args_3, args_4)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexElementsKind<OpIndex, ReduceTypedArrayLengthContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceTypedArrayLength<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_typed_array_length::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy> ReduceOperation_2<ReduceUnreachableContinuation<Next>, T, U, V, (), ()>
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexArrayType<
        OpIndex,
        OpIndex,
        ReduceWasmAllocateArrayContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmAllocateArray<OpIndex, OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: *const ArrayType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_allocate_array::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexStructType<OpIndex, ReduceWasmAllocateStructContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmAllocateStruct<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_allocate_struct::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperation_9<ReduceWasmFXArgBufferContinuation<Next>, T, U, V, (), (), ()> for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmFxArgBuffer<V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_fx_arg_buffer::<T, U, V>(this)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsUsize<ReduceWasmIncCoverageCounterContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmIncCoverageCounter<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: usize) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_inc_coverage_counter::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexU32<OpIndex, ReduceWasmRefFuncContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmRefFunc<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: u32) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_ref_func::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWithArgsJsStackCheckOpKind<ReduceWasmStackCheckContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: ReduceWasmStackCheckWithArgs<V, (), (), (), (), (), (), ()>,
    U: OutputGraph + GraphZone,
    Self: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: JSStackCheckOpKind) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_stack_check::<T, U, V>(this, args)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOptionalOpIndex<OptionalOpIndex, ReduceWasmTrapContinuation<Next>, T, U, V, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmTrap<OptionalOpIndex, V, (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_trap::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsOpIndexValueType<OpIndex, ReduceWasmTypeAnnotationContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmTypeAnnotation<OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: ValueType) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_type_annotation::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith4ArgsOpIndexOptionalOpIndexOptionalOpIndex<
        OpIndex,
        OptionalOpIndex,
        OptionalOpIndex,
        ReduceWasmTypeCastContinuation<Next>,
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
    U: ReduceWasmTypeCast<OpIndex, OptionalOpIndex, OptionalOpIndex, V, (), (), (), (), (), (), (), ()>,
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

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexOptionalOpIndexWasmTypeCheckConfig<
        OpIndex,
        OptionalOpIndex,
        ReduceWasmTypeCheckContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWasmTypeCheck<OpIndex, OptionalOpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_wasm_type_check::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith2ArgsJsWeakCollection<
        OpIndex,
        OpIndex,
        ReduceWeakCollectionGetContinuation<Next>,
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
    U: ReduceWeakCollectionGet<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_weak_collection_get::<T, U, V>(this, args, args_2)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith5ArgsOpIndexWord32PairBinopOpKind<
        OpIndex,
        ReduceWord32PairBinopContinuation<Next>,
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
    U: ReduceWord32PairBinop<OpIndex, V, (), (), (), (), (), (), (), ()>,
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

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndex<OpIndex, ReduceWord64Add3Continuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWord64Add3<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word64_add3::<T, U, V, W>(this, args, args_2, args_3)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith5ArgsOpIndex<OpIndex, ReduceWord64AddSub128BinopContinuation<Next>, T, U, V, W, (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWord64AddSub128Binop<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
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
        TypeInferenceReducer::<Next>::reduce_operation_word64_add_sub128_binop::<T, U, V, W>(
            this, args, args_2, args_3, args_4, args_5,
        )
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy>
    ReduceOperationWith3ArgsOpIndexWord64MulWideOpKind<
        OpIndex,
        ReduceWord64MulWideContinuation<Next>,
        T,
        U,
        V,
        W,
        (),
        (),
    > for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWord64MulWide<OpIndex, V, (), (), (), (), (), W, (), (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_operation(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Word64MulWideOpKind,
    ) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_operation_word64_mul_wide::<T, U, V, W>(this, args, args_2, args_3)
    }
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy>
    ReduceOperationWith7ArgsWord<
        OpIndex,
        OpIndex,
        ReduceWordBinopDeoptOnOverflowContinuation<Next>,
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
    U: ReduceWordBinopDeoptOnOverflow<OpIndex, OpIndex, V, (), (), (), (), (), (), (), ()>,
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
    ReduceOperationWith3ArgsWord<OpIndex, ReduceWordUnaryContinuation<Next>, T, U, V, (), (), ()>
    for TypeInferenceReducer<Next>
where
    T: OutputGraph + GraphZone,
    Self: Asm<T>,
    U: ReduceWordUnary<OpIndex, V, (), (), (), (), (), (), (), ()>,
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

rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith4ArgsOpIndexBlock<V<Word32>, ReduceBranchContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: *mut Block, args_3: *mut Block, args_4: BranchHint) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_branch);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith5ArgsCallTarget<Vector<OpIndex>, ReduceCallContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>: reduce_operation(this: *mut Self, args: V<CallTarget>, args_2: OptionalV<LazyFrameState>, args_3: Vector<OpIndex>, args_4: *const TSCallDescriptor, args_5: OpEffects) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_call_emit_projection_reducer);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperation_19<ReduceCatchBlockBeginContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>>: reduce_operation(this: *mut Self) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_catch_block_begin);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith6ArgsLazyFrameState<OpIndex, Vector<OpIndex>, ReduceFastApiCallContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>: reduce_operation(this: *mut Self, args: V<LazyFrameState>, args_2: OpIndex, args_3: V<Context>, args_4: Vector<OpIndex>, args_5: *const FastApiCallParameters, args_6: ConstVector<RegisterRepresentation>) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_fast_api_call);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith6ArgsObjectObject<OpIndex, OpIndex, OpIndex, ReduceGenericBinopContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: GenericBinopOpKind, args_6: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_generic_binop);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith5ArgsObjectLazyFrameState<OpIndex, OpIndex, OpIndex, ReduceGenericUnopContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: GenericUnopOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_generic_unop);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith2ArgsBlock<ReduceGotoContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>: reduce_operation(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_goto);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith9ArgsJsReceiver<OpIndex, OpIndex, OpIndex, OpIndex, ReduceLoadDictionaryFieldContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: usize, args_6: NameRef, args_7: FeedbackSource, args_8: bool, args_9: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_load_dictionary_field);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith7ArgsJsFunction<OpIndex, OpIndex, OpIndex, OpIndex, OpIndex, ReduceStringLocaleCompareIntlContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: OpIndex, args_5: OpIndex, args_6: OpIndex, args_7: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_string_locale_compare_intl);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith5ArgsOpIndexStringToCaseIntlOpKind<OpIndex, OpIndex, OpIndex, ReduceStringToCaseIntlContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: StringToCaseIntlOpKind, args_5: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_string_to_case_intl);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith4ArgsWord32SwitchOpCase<V<Word32>, ReduceSwitchContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), ()>: reduce_operation(this: *mut Self, args: V<Word32>, args_2: Vector<SwitchOpCase>, args_3: *mut Block, args_4: BranchHint) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_switch);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as ReduceOperationWith5ArgsObjectLazyFrameStateObjectConversion<OpIndex, OpIndex, OpIndex, ReduceToNumberOrNumericContinuation<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>, (), (), ()>: reduce_operation(this: *mut Self, args: OpIndex, args_2: OpIndex, args_3: OpIndex, args_4: ObjectConversion, args_5: LazyDeoptOnThrow) -> OpIndex = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::reduce_operation_to_number_or_numeric);

pub trait RefineTypeFromInputGraph: Sized {
    unsafe fn refine_type_from_input_graph(this: *mut Self, index: OpIndex, og_type: *const Type, ig_type: *const Type);
}

pub trait GetType: Sized {
    unsafe fn get_type(this: *mut Self, index: OpIndex) -> Type;
}

#[cfg(not(feature = "libv8.so"))]
impl<
    Op: Copy,
    Continuation: Copy,
    Next: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    Z: Copy,
    T2: Copy,
    T2_2: Copy,
    T2_3: Copy,
    T2_4: Copy,
    T2_5: Copy,
    T2_6: Copy,
    T2_7: Copy,
    T2_8: Copy,
    T2_9: Copy,
    T2_10: Copy,
    T2_11: Copy,
    T2_12: Copy,
    T2_13: Copy,
    T2_14: Copy,
    T2_15: Copy,
    T2_16: Copy,
    T2_17: Copy,
    T2_18: Copy,
    T2_19: Copy,
    T2_20: Copy,
    T2_21: Copy,
    T2_22: Copy,
    T2_23: Copy,
>
    ReduceInputGraphOperation<
        Op,
        Continuation,
        T,
        U,
        V,
        W,
        X,
        Y,
        Z,
        T2,
        0,
        T2_2,
        T2_3,
        T2_4,
        T2_5,
        T2_6,
        T2_7,
        T2_8,
        T2_9,
        T2_10,
        T2_11,
        T2_12,
        T2_13,
        T2_14,
        T2_15,
        T2_16,
        T2_17,
        T2_18,
        T2_19,
        T2_20,
        T2_21,
        T2_22,
        T2_23,
    > for TypeInferenceReducer<Next>
where
    Continuation: ReduceInputGraph<Op, T, U, T2_17, T2_21, T2_22, T2_23, T2_7, T2_8, (), (), T2_9, T2_10> + New<Next>,
    Op: OutputsRep,
    Self: GetType + RefineTypeFromInputGraph,
{
    #[inline(always)]
    unsafe fn reduce_input_graph_operation(this: *mut Self, ig_index: OpIndex, operation: *const Op) -> OpIndex {
        TypeInferenceReducer::<Next>::reduce_input_graph_operation::<
            Op,
            Continuation,
            T,
            U,
            V,
            W,
            X,
            Y,
            Z,
            T2,
            T2_2,
            T2_3,
            T2_4,
            T2_5,
            T2_6,
            T2_7,
            T2_8,
            T2_9,
            T2_10,
            T2_11,
            T2_12,
            T2_13,
            T2_14,
            T2_15,
            T2_16,
            T2_17,
            T2_18,
            T2_19,
            T2_20,
            T2_21,
            T2_22,
            T2_23,
        >(this, ig_index, operation)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Next: Copy, T: Copy> Bind<T, (), (), (), (), (), (), (), (), (), ()> for TypeInferenceReducer<Next>
where
    T: GraphZone + OutputGraph,
    Self: Asm<T>,
    __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex) -> Type>:
        ConstructAvailableNumberingSystemsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>>,
    __policy_func<unsafe fn(*const __policy_storage, *mut OpIndex, *const Type)>:
        ConstructAvailableCollationsClosure<TypeInferenceReducerRefineTypesAfterBranchClosure<Next>>,
{
    #[inline(always)]
    unsafe fn bind(this: *mut Self, new_block: *mut Block) { TypeInferenceReducer::<Next>::bind::<T>(this, new_block) }
}

impl<Next: Copy> CallWithSeed<OpIndex, Type, 0, 0> for TypeInferenceReducerRefineTypesAfterBranchClosure_2<Next>
where
    TypeInferenceReducer<Next>: GetType,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex) -> Type {
        TypeInferenceReducerRefineTypesAfterBranchClosure_2::<Next>::call(this, index)
    }
}

impl<Next: Copy> Call<OpIndex, *const Type> for TypeInferenceReducerRefineTypesAfterBranchClosure<Next> {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: OpIndex, refined_type: *const Type) {
        TypeInferenceReducerRefineTypesAfterBranchClosure::<Next>::call(this, index, refined_type)
    }
}

rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReducePendingLoopPhi<()>: reduce_pending_loop_phi(this: *mut Self, first: OpIndex, rep: RegisterRepresentation) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_pending_loop_phi);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as ReducePhi<(), ()>: reduce_phi(this: *mut Self, inputs: ConstVector<OpIndex>, rep: RegisterRepresentation) -> OpIndex = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::reduce_phi);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as RemoveLast: remove_last(this: *mut Self, index_of_last_operation: OpIndex) = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::remove_last);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as RefineTypeFromInputGraph: refine_type_from_input_graph(this: *mut Self, index: OpIndex, og_type: *const Type, ig_type: *const Type) = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::refine_type_from_input_graph);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as RefineTypeFromInputGraph: refine_type_from_input_graph(this: *mut Self, index: OpIndex, og_type: *const Type, ig_type: *const Type) = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::refine_type_from_input_graph);
rt::forward!(TypeInferenceReducer<AssemblerOpInterfaceAssertTypesReducer> as GetType: get_type(this: *mut Self, index: OpIndex) -> Type = TypeInferenceReducer::<AssemblerOpInterfaceAssertTypesReducer>::get_type);
rt::forward!(TypeInferenceReducer<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>> as GetType: get_type(this: *mut Self, index: OpIndex) -> Type = TypeInferenceReducer::<EmitProjectionReducer<AssemblerOpInterfaceTypedOptimizationsReducer>>::get_type);

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/type_inference_reducer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
