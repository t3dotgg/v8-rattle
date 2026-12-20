// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assert-types-reducer.h

use crate::builtin_definitions::builtin;
use crate::lib::__memory::allocator::allocator;
use crate::lib::initializer_list::initializer_list;
use crate::opaque::CanThrowTag;
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_02473;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, Assembler_GraphVisitor_18f2, EmitProjectionReducer, GraphEmitter_f757,
    ReducerBase,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, ConstOrV_Word64_usize, LazyFrameState, OpIndex, V};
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
    Simd256LoadTransformOp, Simd256ShiftOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp,
    Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp,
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
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::RegisterRepresentation;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    CanBeTyped_5393, CanBeTyped_59df, CanBeTyped_AbortCSADcheckOp, CanBeTyped_AllocateOp,
    CanBeTyped_AnyConvertExternOp, CanBeTyped_ArgumentsLengthOp, CanBeTyped_ArrayAtomicRMWOp, CanBeTyped_ArrayGetOp,
    CanBeTyped_ArrayLengthOp, CanBeTyped_ArraySetOp, CanBeTyped_AssertNotNullOp, CanBeTyped_AssumeMapOp,
    CanBeTyped_AtomicRMWOp, CanBeTyped_AtomicWord32PairOp, CanBeTyped_BigIntBinopOp, CanBeTyped_BigIntComparisonOp,
    CanBeTyped_BigIntUnaryOp, CanBeTyped_BitcastWord32PairToFloat64Op, CanBeTyped_BranchOp, CanBeTyped_CallOp,
    CanBeTyped_CatchBlockBeginOp, CanBeTyped_ChangeOp, CanBeTyped_ChangeOrDeoptOp,
    CanBeTyped_CheckEqualsInternalizedStringOp, CanBeTyped_CheckExceptionOp, CanBeTyped_CheckHomomorphicOp,
    CanBeTyped_CheckMaglevTypeOp, CanBeTyped_CheckMapsOp, CanBeTyped_CheckTurboshaftTypeOfOp,
    CanBeTyped_CheckedClosureOp, CanBeTyped_CommentOp, CanBeTyped_CompareMapsOp, CanBeTyped_ComparisonOp,
    CanBeTyped_ConvertJSPrimitiveToObjectOp, CanBeTyped_ConvertJSPrimitiveToUntaggedOp, CanBeTyped_ConvertOp,
    CanBeTyped_ConvertUntaggedToJSPrimitiveOp, CanBeTyped_ConvertWordToSmiOrDeoptOp, CanBeTyped_DeadOp,
    CanBeTyped_DebugBreakOp, CanBeTyped_DebugPrintOp, CanBeTyped_DeoptimizeIfOp, CanBeTyped_DeoptimizeOp,
    CanBeTyped_DidntThrowOp, CanBeTyped_DoubleArrayMinMaxOp, CanBeTyped_EnsureWritableFastElementsOp,
    CanBeTyped_ExternConvertAnyOp, CanBeTyped_FastApiCallOp, CanBeTyped_FindOrderedHashEntryOp,
    CanBeTyped_Float64SameValueOp, CanBeTyped_FloatBinopOp, CanBeTyped_FloatIsOp, CanBeTyped_FloatUnaryOp,
    CanBeTyped_FrameConstantOp, CanBeTyped_FrameStateOp, CanBeTyped_GenericBinopOp, CanBeTyped_GenericUnopOp,
    CanBeTyped_GlobalGetOp, CanBeTyped_GlobalSetOp, CanBeTyped_GotoOp, CanBeTyped_IsNullOp,
    CanBeTyped_IsRootConstantOp, CanBeTyped_JSStackCheckOp, CanBeTyped_LoadDataViewElementOp,
    CanBeTyped_LoadDictionaryFieldOp, CanBeTyped_LoadExternalPointerOp, CanBeTyped_LoadFieldByIndexOp,
    CanBeTyped_LoadMessageOp, CanBeTyped_LoadOp, CanBeTyped_LoadStackArgumentOp, CanBeTyped_LoadStackPointerOp,
    CanBeTyped_LoadTrustedPointerOp, CanBeTyped_LoadTypedElementOp, CanBeTyped_MajorGCForCompilerTestingOp,
    CanBeTyped_MakeTupleOp, CanBeTyped_MaybeGrowFastElementsOp, CanBeTyped_MemoryBarrierOp, CanBeTyped_MemoryCopyOp,
    CanBeTyped_MemoryFillOp, CanBeTyped_NewArgumentsElementsOp, CanBeTyped_NewArrayOp, CanBeTyped_NewConsStringOp,
    CanBeTyped_NullOp, CanBeTyped_ObjectIsNumericValueOp, CanBeTyped_ObjectIsOp, CanBeTyped_OsrValueOp,
    CanBeTyped_OverflowCheckedBinopOp, CanBeTyped_OverflowCheckedUnaryOp, CanBeTyped_ParameterOp, CanBeTyped_PauseOp,
    CanBeTyped_PendingLoopPhiOp, CanBeTyped_PhiOp, CanBeTyped_PrepareForLoopOp, CanBeTyped_ProcessWasmArgumentOp,
    CanBeTyped_ProjectionOp, CanBeTyped_RetainOp, CanBeTyped_ReturnOp, CanBeTyped_RootConstantOp,
    CanBeTyped_RttCanonOp, CanBeTyped_RuntimeAbortOp, CanBeTyped_SameValueOp, CanBeTyped_SelectOp,
    CanBeTyped_SetStackPointerOp, CanBeTyped_ShiftOp, CanBeTyped_Simd128BinopOp, CanBeTyped_Simd128ConstantOp,
    CanBeTyped_Simd128ExtractLaneOp, CanBeTyped_Simd128LaneMemoryOp, CanBeTyped_Simd128LoadPairDeinterleaveOp,
    CanBeTyped_Simd128LoadTransformOp, CanBeTyped_Simd128MoveLaneOp, CanBeTyped_Simd128ReduceOp,
    CanBeTyped_Simd128ReplaceLaneOp, CanBeTyped_Simd128ShiftOp, CanBeTyped_Simd128ShuffleOp, CanBeTyped_Simd128SplatOp,
    CanBeTyped_Simd128TernaryOp, CanBeTyped_Simd128TestOp, CanBeTyped_Simd128UnaryOp, CanBeTyped_Simd256BinopOp,
    CanBeTyped_Simd256ConstantOp, CanBeTyped_Simd256Extract128LaneOp, CanBeTyped_Simd256LoadTransformOp,
    CanBeTyped_Simd256ShiftOp, CanBeTyped_Simd256ShufdOp, CanBeTyped_Simd256ShufpsOp, CanBeTyped_Simd256SplatOp,
    CanBeTyped_Simd256TernaryOp, CanBeTyped_Simd256UnaryOp, CanBeTyped_Simd256UnpackOp, CanBeTyped_SimdPack128To256Op,
    CanBeTyped_StackPointerGreaterThanOp, CanBeTyped_StackSlotOp, CanBeTyped_StaticAssertOp,
    CanBeTyped_StoreDataViewElementOp, CanBeTyped_StoreMessageOp, CanBeTyped_StoreOp, CanBeTyped_StoreTypedElementOp,
    CanBeTyped_StringAsWtf16Op, CanBeTyped_StringAtOp, CanBeTyped_StringComparisonOp, CanBeTyped_StringConcatOp,
    CanBeTyped_StringFromCodePointAtOp, CanBeTyped_StringIndexOfOp, CanBeTyped_StringLengthOp,
    CanBeTyped_StringLocaleCompareIntlOp, CanBeTyped_StringOrOddballStrictEqualOp,
    CanBeTyped_StringPrepareForGetCodeUnitOp, CanBeTyped_StringSliceOp, CanBeTyped_StringSubstringOp,
    CanBeTyped_StringToCaseIntlOp, CanBeTyped_StructAtomicRMWOp, CanBeTyped_StructGetOp, CanBeTyped_StructSetOp,
    CanBeTyped_SwitchOp, CanBeTyped_TaggedBitcastOp, CanBeTyped_TailCallOp, CanBeTyped_ToNumberOrNumericOp,
    CanBeTyped_TransitionAndStoreArrayElementOp, CanBeTyped_TransitionElementsKindOp, CanBeTyped_TrapIfOp,
    CanBeTyped_TruncateJSPrimitiveToUntaggedOp, CanBeTyped_TryChangeOp, CanBeTyped_TypedArrayLengthOp,
    CanBeTyped_UnreachableOp, CanBeTyped_WasmAllocateArrayOp, CanBeTyped_WasmAllocateStructOp,
    CanBeTyped_WasmFXArgBufferOp, CanBeTyped_WasmIncCoverageCounterOp, CanBeTyped_WasmRefFuncOp,
    CanBeTyped_WasmStackCheckOp, CanBeTyped_WasmTrapOp, CanBeTyped_WasmTypeAnnotationOp, CanBeTyped_WasmTypeCastOp,
    CanBeTyped_WasmTypeCheckOp, CanBeTyped_WeakCollectionGetOp, CanBeTyped_Word32PairBinopOp, CanBeTyped_Word64Add3Op,
    CanBeTyped_Word64AddSub128BinopOp, CanBeTyped_Word64MulWideOp, CanBeTyped_WordBinopDeoptOnOverflowOp,
    CanBeTyped_WordBinopOp, CanBeTyped_WordUnaryOp, CanBeTyped_c244, CanBeTyped_f07a, CanBeTyped_f8c1,
    TypeInferenceReducer_7c92,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_fa3e, UniformReducerAdapter_fa3e_ReduceAbortCSADcheckContinuation,
    UniformReducerAdapter_fa3e_ReduceAllocateContinuation,
    UniformReducerAdapter_fa3e_ReduceAnyConvertExternContinuation,
    UniformReducerAdapter_fa3e_ReduceArgumentsLengthContinuation,
    UniformReducerAdapter_fa3e_ReduceArrayAtomicRMWContinuation, UniformReducerAdapter_fa3e_ReduceArrayGetContinuation,
    UniformReducerAdapter_fa3e_ReduceArrayLengthContinuation, UniformReducerAdapter_fa3e_ReduceArraySetContinuation,
    UniformReducerAdapter_fa3e_ReduceAssertNotNullContinuation, UniformReducerAdapter_fa3e_ReduceAssumeMapContinuation,
    UniformReducerAdapter_fa3e_ReduceAtomicRMWContinuation,
    UniformReducerAdapter_fa3e_ReduceAtomicWord32PairContinuation,
    UniformReducerAdapter_fa3e_ReduceBigIntBinopContinuation,
    UniformReducerAdapter_fa3e_ReduceBigIntComparisonContinuation,
    UniformReducerAdapter_fa3e_ReduceBigIntUnaryContinuation,
    UniformReducerAdapter_fa3e_ReduceBitcastWord32PairToFloat64Continuation,
    UniformReducerAdapter_fa3e_ReduceBranchContinuation, UniformReducerAdapter_fa3e_ReduceCallContinuation,
    UniformReducerAdapter_fa3e_ReduceCatchBlockBeginContinuation, UniformReducerAdapter_fa3e_ReduceChangeContinuation,
    UniformReducerAdapter_fa3e_ReduceChangeOrDeoptContinuation,
    UniformReducerAdapter_fa3e_ReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapter_fa3e_ReduceCheckExceptionContinuation,
    UniformReducerAdapter_fa3e_ReduceCheckHomomorphicContinuation,
    UniformReducerAdapter_fa3e_ReduceCheckMaglevTypeContinuation,
    UniformReducerAdapter_fa3e_ReduceCheckMapsContinuation,
    UniformReducerAdapter_fa3e_ReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapter_fa3e_ReduceCheckedClosureContinuation, UniformReducerAdapter_fa3e_ReduceCommentContinuation,
    UniformReducerAdapter_fa3e_ReduceCompareMapsContinuation, UniformReducerAdapter_fa3e_ReduceComparisonContinuation,
    UniformReducerAdapter_fa3e_ReduceConstantContinuation, UniformReducerAdapter_fa3e_ReduceConvertContinuation,
    UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapter_fa3e_ReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapter_fa3e_ReduceConvertWordToSmiOrDeoptContinuation,
    UniformReducerAdapter_fa3e_ReduceDeadContinuation, UniformReducerAdapter_fa3e_ReduceDebugBreakContinuation,
    UniformReducerAdapter_fa3e_ReduceDebugPrintContinuation, UniformReducerAdapter_fa3e_ReduceDeoptimizeContinuation,
    UniformReducerAdapter_fa3e_ReduceDeoptimizeIfContinuation, UniformReducerAdapter_fa3e_ReduceDidntThrowContinuation,
    UniformReducerAdapter_fa3e_ReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapter_fa3e_ReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapter_fa3e_ReduceExternConvertAnyContinuation,
    UniformReducerAdapter_fa3e_ReduceFastApiCallContinuation,
    UniformReducerAdapter_fa3e_ReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapter_fa3e_ReduceFloat64SameValueContinuation,
    UniformReducerAdapter_fa3e_ReduceFloatBinopContinuation, UniformReducerAdapter_fa3e_ReduceFloatIsContinuation,
    UniformReducerAdapter_fa3e_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_fa3e_ReduceFrameConstantContinuation,
    UniformReducerAdapter_fa3e_ReduceFrameStateContinuation, UniformReducerAdapter_fa3e_ReduceGenericBinopContinuation,
    UniformReducerAdapter_fa3e_ReduceGenericUnopContinuation,
    UniformReducerAdapter_fa3e_ReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_fa3e_ReduceGlobalGetContinuation, UniformReducerAdapter_fa3e_ReduceGlobalSetContinuation,
    UniformReducerAdapter_fa3e_ReduceGotoContinuation, UniformReducerAdapter_fa3e_ReduceIsNullContinuation,
    UniformReducerAdapter_fa3e_ReduceIsRootConstantContinuation,
    UniformReducerAdapter_fa3e_ReduceJSStackCheckContinuation, UniformReducerAdapter_fa3e_ReduceLoadContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadDataViewElementContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadFieldByIndexContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadMessageContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadStackArgumentContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadStackPointerContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadTrustedPointerContinuation,
    UniformReducerAdapter_fa3e_ReduceLoadTypedElementContinuation,
    UniformReducerAdapter_fa3e_ReduceMajorGCForCompilerTestingContinuation,
    UniformReducerAdapter_fa3e_ReduceMakeTupleContinuation,
    UniformReducerAdapter_fa3e_ReduceMaybeGrowFastElementsContinuation,
    UniformReducerAdapter_fa3e_ReduceMemoryBarrierContinuation,
    UniformReducerAdapter_fa3e_ReduceMemoryCopyContinuation, UniformReducerAdapter_fa3e_ReduceMemoryFillContinuation,
    UniformReducerAdapter_fa3e_ReduceNewArgumentsElementsContinuation,
    UniformReducerAdapter_fa3e_ReduceNewArrayContinuation, UniformReducerAdapter_fa3e_ReduceNewConsStringContinuation,
    UniformReducerAdapter_fa3e_ReduceNullContinuation, UniformReducerAdapter_fa3e_ReduceObjectIsContinuation,
    UniformReducerAdapter_fa3e_ReduceObjectIsNumericValueContinuation,
    UniformReducerAdapter_fa3e_ReduceOsrValueContinuation,
    UniformReducerAdapter_fa3e_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_fa3e_ReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapter_fa3e_ReduceParameterContinuation, UniformReducerAdapter_fa3e_ReducePauseContinuation,
    UniformReducerAdapter_fa3e_ReducePendingLoopPhiContinuation, UniformReducerAdapter_fa3e_ReducePhiContinuation,
    UniformReducerAdapter_fa3e_ReducePrepareForLoopContinuation,
    UniformReducerAdapter_fa3e_ReduceProcessWasmArgumentContinuation,
    UniformReducerAdapter_fa3e_ReduceProjectionContinuation, UniformReducerAdapter_fa3e_ReduceRetainContinuation,
    UniformReducerAdapter_fa3e_ReduceReturnContinuation, UniformReducerAdapter_fa3e_ReduceRootConstantContinuation,
    UniformReducerAdapter_fa3e_ReduceRttCanonContinuation, UniformReducerAdapter_fa3e_ReduceRuntimeAbortContinuation,
    UniformReducerAdapter_fa3e_ReduceSameValueContinuation, UniformReducerAdapter_fa3e_ReduceSelectContinuation,
    UniformReducerAdapter_fa3e_ReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_fa3e_ReduceSetStackPointerContinuation, UniformReducerAdapter_fa3e_ReduceShiftContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128BinopContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128ConstantContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128LaneMemoryContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128LoadPairDeinterleaveContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128LoadTransformContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128MoveLaneContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128ReduceContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128ReplaceLaneContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128ShiftContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128ShuffleContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128SplatContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128TernaryContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128TestContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd128UnaryContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256BinopContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256ConstantContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256Extract128LaneContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256LoadTransformContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256ShiftContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256ShufdContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256ShufpsContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256SplatContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256TernaryContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256UnaryContinuation,
    UniformReducerAdapter_fa3e_ReduceSimd256UnpackContinuation,
    UniformReducerAdapter_fa3e_ReduceSimdPack128To256Continuation,
    UniformReducerAdapter_fa3e_ReduceStackPointerGreaterThanContinuation,
    UniformReducerAdapter_fa3e_ReduceStackSlotContinuation, UniformReducerAdapter_fa3e_ReduceStaticAssertContinuation,
    UniformReducerAdapter_fa3e_ReduceStoreContinuation,
    UniformReducerAdapter_fa3e_ReduceStoreDataViewElementContinuation,
    UniformReducerAdapter_fa3e_ReduceStoreMessageContinuation,
    UniformReducerAdapter_fa3e_ReduceStoreTypedElementContinuation,
    UniformReducerAdapter_fa3e_ReduceStringAsWtf16Continuation, UniformReducerAdapter_fa3e_ReduceStringAtContinuation,
    UniformReducerAdapter_fa3e_ReduceStringComparisonContinuation,
    UniformReducerAdapter_fa3e_ReduceStringConcatContinuation,
    UniformReducerAdapter_fa3e_ReduceStringFromCodePointAtContinuation,
    UniformReducerAdapter_fa3e_ReduceStringIndexOfContinuation,
    UniformReducerAdapter_fa3e_ReduceStringLengthContinuation,
    UniformReducerAdapter_fa3e_ReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapter_fa3e_ReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapter_fa3e_ReduceStringPrepareForGetCodeUnitContinuation,
    UniformReducerAdapter_fa3e_ReduceStringSliceContinuation,
    UniformReducerAdapter_fa3e_ReduceStringSubstringContinuation,
    UniformReducerAdapter_fa3e_ReduceStringToCaseIntlContinuation,
    UniformReducerAdapter_fa3e_ReduceStructAtomicRMWContinuation,
    UniformReducerAdapter_fa3e_ReduceStructGetContinuation, UniformReducerAdapter_fa3e_ReduceStructSetContinuation,
    UniformReducerAdapter_fa3e_ReduceSwitchContinuation, UniformReducerAdapter_fa3e_ReduceTaggedBitcastContinuation,
    UniformReducerAdapter_fa3e_ReduceTailCallContinuation,
    UniformReducerAdapter_fa3e_ReduceToNumberOrNumericContinuation,
    UniformReducerAdapter_fa3e_ReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapter_fa3e_ReduceTransitionElementsKindContinuation,
    UniformReducerAdapter_fa3e_ReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapter_fa3e_ReduceTrapIfContinuation,
    UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapter_fa3e_ReduceTryChangeContinuation,
    UniformReducerAdapter_fa3e_ReduceTypedArrayLengthContinuation,
    UniformReducerAdapter_fa3e_ReduceUnreachableContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmAllocateArrayContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmAllocateStructContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmFXArgBufferContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmIncCoverageCounterContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmRefFuncContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmStackCheckContinuation, UniformReducerAdapter_fa3e_ReduceWasmTrapContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmTypeAnnotationContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmTypeCastContinuation,
    UniformReducerAdapter_fa3e_ReduceWasmTypeCheckContinuation,
    UniformReducerAdapter_fa3e_ReduceWeakCollectionGetContinuation,
    UniformReducerAdapter_fa3e_ReduceWord32PairBinopContinuation,
    UniformReducerAdapter_fa3e_ReduceWord64Add3Continuation,
    UniformReducerAdapter_fa3e_ReduceWord64AddSub128BinopContinuation,
    UniformReducerAdapter_fa3e_ReduceWord64MulWideContinuation, UniformReducerAdapter_fa3e_ReduceWordBinopContinuation,
    UniformReducerAdapter_fa3e_ReduceWordBinopDeoptOnOverflowContinuation,
    UniformReducerAdapter_fa3e_ReduceWordUnaryContinuation,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::turboshaft_types::TurboshaftType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertTypesReducer_be4f {
    pub base: UniformReducerAdapter_fa3e,
    pub isolate_: *mut Isolate,
    /// We cannot emit type assertions in graphs that have lowered fast api
    /// calls that can throw, because a call to the type assertion builtin could
    /// be emitted between the throwing call and the branch to the handler. This
    /// will violate checks that we are not crossing runtime boundaries while an
    /// exception is still pending.
    pub type_assertions_allowed_: bool,
}

impl AssertTypesReducer_be4f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter_fa3e::turboshaft_ctor_0bb4c(this as *mut UniformReducerAdapter_fa3e);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_18f2::data(Self::Asm(this)));
        (*this).type_assertions_allowed_ =
            !PipelineData::graph_has_lowered_fast_api_calls(Assembler_GraphVisitor_18f2::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UniformReducerAdapter_fa3e::turboshaft_dtor_6cde7(this as *mut UniformReducerAdapter_fa3e);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_18f2 {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_GraphVisitor_18f2
    }

    #[inline]
    pub unsafe fn NoContextConstant(this: *mut Self) -> Tagged_Smi { Smi::FromInt(Context::kNoContext) }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_f2cc(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAbortCSADcheckContinuation::turboshaft_ReduceInputGraph_OpIndex_AbortCSADcheckOp_ref_40f88(&mut UniformReducerAdapter_fa3e_ReduceAbortCSADcheckContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AbortCSADcheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AbortCSADcheckOp>::IsBlockTerminator::<
            { OperationT::<AbortCSADcheckOp>::turboshaft_opcode_dd0f8 },
        >() {
            return og_index;
        }
        let reps = AbortCSADcheckOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AllocateOp_4f53(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AllocateOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAllocateContinuation::turboshaft_ReduceInputGraph_OpIndex_AllocateOp_ref_776a9(&mut UniformReducerAdapter_fa3e_ReduceAllocateContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AllocateOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AllocateOp>::IsBlockTerminator::<{ OperationT::<AllocateOp>::turboshaft_opcode_34417 }>() {
            return og_index;
        }
        let reps = AllocateOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7e51(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AnyConvertExternOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAnyConvertExternContinuation::turboshaft_ReduceInputGraph_OpIndex_AnyConvertExternOp_ref_ba19b(&mut UniformReducerAdapter_fa3e_ReduceAnyConvertExternContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AnyConvertExternOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AnyConvertExternOp>::IsBlockTerminator::<
            { OperationT::<AnyConvertExternOp>::turboshaft_opcode_96102 },
        >() {
            return og_index;
        }
        let reps = AnyConvertExternOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a004(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArgumentsLengthOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceArgumentsLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_ArgumentsLengthOp_ref_e3e36(&mut UniformReducerAdapter_fa3e_ReduceArgumentsLengthContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArgumentsLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArgumentsLengthOp>::IsBlockTerminator::<
            { OperationT::<ArgumentsLengthOp>::turboshaft_opcode_78ee3 },
        >() {
            return og_index;
        }
        let reps = ArgumentsLengthOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayAtomicRMWOp_d6ec(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayAtomicRMWOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceArrayAtomicRMWContinuation::turboshaft_ReduceInputGraph_OpIndex_ArrayAtomicRMWOp_ref_ef880(&mut UniformReducerAdapter_fa3e_ReduceArrayAtomicRMWContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArrayAtomicRMWOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArrayAtomicRMWOp>::IsBlockTerminator::<
            { OperationT::<ArrayAtomicRMWOp>::turboshaft_opcode_6f847 },
        >() {
            return og_index;
        }
        let reps = ArrayAtomicRMWOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayGetOp_0d77(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayGetOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceArrayGetContinuation::turboshaft_ReduceInputGraph_OpIndex_ArrayGetOp_ref_cde84(&mut UniformReducerAdapter_fa3e_ReduceArrayGetContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArrayGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArrayGetOp>::IsBlockTerminator::<{ OperationT::<ArrayGetOp>::turboshaft_opcode_83b63 }>() {
            return og_index;
        }
        let reps = ArrayGetOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArrayLengthOp_9899(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArrayLengthOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceArrayLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_ArrayLengthOp_ref_84fa2(&mut UniformReducerAdapter_fa3e_ReduceArrayLengthContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArrayLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArrayLengthOp>::IsBlockTerminator::<{ OperationT::<ArrayLengthOp>::turboshaft_opcode_b2b85 }>()
        {
            return og_index;
        }
        let reps = ArrayLengthOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ArraySetOp_7e10(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ArraySetOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceArraySetContinuation::turboshaft_ReduceInputGraph_OpIndex_ArraySetOp_ref_40dad(&mut UniformReducerAdapter_fa3e_ReduceArraySetContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArraySetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ArraySetOp>::IsBlockTerminator::<{ OperationT::<ArraySetOp>::turboshaft_opcode_5decc }>() {
            return og_index;
        }
        let reps = ArraySetOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssertNotNullOp_1899(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssertNotNullOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAssertNotNullContinuation::turboshaft_ReduceInputGraph_OpIndex_AssertNotNullOp_ref_1622b(&mut UniformReducerAdapter_fa3e_ReduceAssertNotNullContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AssertNotNullOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AssertNotNullOp>::IsBlockTerminator::<{ OperationT::<AssertNotNullOp>::turboshaft_opcode_29378 }>(
        ) {
            return og_index;
        }
        let reps = AssertNotNullOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AssumeMapOp_8676(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AssumeMapOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAssumeMapContinuation::turboshaft_ReduceInputGraph_OpIndex_AssumeMapOp_ref_bd5cf(&mut UniformReducerAdapter_fa3e_ReduceAssumeMapContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AssumeMapOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AssumeMapOp>::IsBlockTerminator::<{ OperationT::<AssumeMapOp>::turboshaft_opcode_43bd1 }>() {
            return og_index;
        }
        let reps = AssumeMapOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AtomicRMWOp_3461(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicRMWOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAtomicRMWContinuation::turboshaft_ReduceInputGraph_OpIndex_AtomicRMWOp_ref_5804a(&mut UniformReducerAdapter_fa3e_ReduceAtomicRMWContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AtomicRMWOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AtomicRMWOp>::IsBlockTerminator::<{ OperationT::<AtomicRMWOp>::turboshaft_opcode_41155 }>() {
            return og_index;
        }
        let reps = AtomicRMWOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_55ff(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AtomicWord32PairOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAtomicWord32PairContinuation::turboshaft_ReduceInputGraph_OpIndex_AtomicWord32PairOp_ref_99d4c(&mut UniformReducerAdapter_fa3e_ReduceAtomicWord32PairContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AtomicWord32PairOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<AtomicWord32PairOp>::IsBlockTerminator::<
            { OperationT::<AtomicWord32PairOp>::turboshaft_opcode_3b5c3 },
        >() {
            return og_index;
        }
        let reps = AtomicWord32PairOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntBinopOp_9343(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntBinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceBigIntBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_BigIntBinopOp_ref_6ac64(&mut UniformReducerAdapter_fa3e_ReduceBigIntBinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BigIntBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BigIntBinopOp>::IsBlockTerminator::<{ OperationT::<BigIntBinopOp>::turboshaft_opcode_7969b }>()
        {
            return og_index;
        }
        let reps = BigIntBinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5f51(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntComparisonOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceBigIntComparisonContinuation::turboshaft_ReduceInputGraph_OpIndex_BigIntComparisonOp_ref_beb24(&mut UniformReducerAdapter_fa3e_ReduceBigIntComparisonContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BigIntComparisonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BigIntComparisonOp>::IsBlockTerminator::<
            { OperationT::<BigIntComparisonOp>::turboshaft_opcode_8c69f },
        >() {
            return og_index;
        }
        let reps = BigIntComparisonOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BigIntUnaryOp_1a62(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BigIntUnaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceBigIntUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_BigIntUnaryOp_ref_abdea(&mut UniformReducerAdapter_fa3e_ReduceBigIntUnaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BigIntUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BigIntUnaryOp>::IsBlockTerminator::<{ OperationT::<BigIntUnaryOp>::turboshaft_opcode_6b0a1 }>()
        {
            return og_index;
        }
        let reps = BigIntUnaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5979(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BitcastWord32PairToFloat64Op,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceBitcastWord32PairToFloat64Continuation::turboshaft_ReduceInputGraph_OpIndex_BitcastWord32PairToFloat64Op_ref_44805(&mut UniformReducerAdapter_fa3e_ReduceBitcastWord32PairToFloat64Continuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BitcastWord32PairToFloat64Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BitcastWord32PairToFloat64Op>::IsBlockTerminator::<
            { OperationT::<BitcastWord32PairToFloat64Op>::turboshaft_opcode_804f5 },
        >() {
            return og_index;
        }
        let reps = BitcastWord32PairToFloat64Op::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_BranchOp_8314(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const BranchOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceBranchContinuation::turboshaft_ReduceInputGraph_OpIndex_BranchOp_ref_0b310(
                &mut UniformReducerAdapter_fa3e_ReduceBranchContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BranchOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<BranchOp>::IsBlockTerminator::<{ OperationT::<BranchOp>::turboshaft_opcode_5cf51 }>() {
            return og_index;
        }
        let reps = BranchOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CallOp_ReduceCallContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CallOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceCallContinuation::turboshaft_ReduceInputGraph_OpIndex_CallOp_ref_b6f5b(
                &mut UniformReducerAdapter_fa3e_ReduceCallContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CallOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CallOp>::IsBlockTerminator::<{ OperationT::<CallOp>::turboshaft_opcode_d52f4 }>() {
            return og_index;
        }
        let reps = CallOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b97d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CatchBlockBeginOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCatchBlockBeginContinuation::turboshaft_ReduceInputGraph_OpIndex_CatchBlockBeginOp_ref_2de95(&mut UniformReducerAdapter_fa3e_ReduceCatchBlockBeginContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CatchBlockBeginOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CatchBlockBeginOp>::IsBlockTerminator::<
            { OperationT::<CatchBlockBeginOp>::turboshaft_opcode_32807 },
        >() {
            return og_index;
        }
        let reps = CatchBlockBeginOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOp_a1b4(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceChangeContinuation::turboshaft_ReduceInputGraph_OpIndex_ChangeOp_ref_55a64(
                &mut UniformReducerAdapter_fa3e_ReduceChangeContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ChangeOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ChangeOp>::IsBlockTerminator::<{ OperationT::<ChangeOp>::turboshaft_opcode_5ad2a }>() {
            return og_index;
        }
        let reps = ChangeOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ChangeOrDeoptOp_ed32(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ChangeOrDeoptOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceChangeOrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_ChangeOrDeoptOp_ref_ffb5d(&mut UniformReducerAdapter_fa3e_ReduceChangeOrDeoptContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ChangeOrDeoptOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ChangeOrDeoptOp>::IsBlockTerminator::<{ OperationT::<ChangeOrDeoptOp>::turboshaft_opcode_28cb3 }>(
        ) {
            return og_index;
        }
        let reps = ChangeOrDeoptOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fce3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckEqualsInternalizedStringOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckEqualsInternalizedStringContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckEqualsInternalizedStringOp_ref_4e211(&mut UniformReducerAdapter_fa3e_ReduceCheckEqualsInternalizedStringContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckEqualsInternalizedStringOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckEqualsInternalizedStringOp>::IsBlockTerminator::<
            { OperationT::<CheckEqualsInternalizedStringOp>::turboshaft_opcode_b488e },
        >() {
            return og_index;
        }
        let reps = CheckEqualsInternalizedStringOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckExceptionOp_69a8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckExceptionOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckExceptionContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckExceptionOp_ref_34d07(&mut UniformReducerAdapter_fa3e_ReduceCheckExceptionContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckExceptionOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckExceptionOp>::IsBlockTerminator::<
            { OperationT::<CheckExceptionOp>::turboshaft_opcode_aaa9c },
        >() {
            return og_index;
        }
        let reps = CheckExceptionOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f29a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckHomomorphicOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckHomomorphicContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckHomomorphicOp_ref_466a8(&mut UniformReducerAdapter_fa3e_ReduceCheckHomomorphicContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckHomomorphicOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckHomomorphicOp>::IsBlockTerminator::<
            { OperationT::<CheckHomomorphicOp>::turboshaft_opcode_1d06b },
        >() {
            return og_index;
        }
        let reps = CheckHomomorphicOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_44d1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMaglevTypeOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckMaglevTypeContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckMaglevTypeOp_ref_09a95(&mut UniformReducerAdapter_fa3e_ReduceCheckMaglevTypeContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckMaglevTypeOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckMaglevTypeOp>::IsBlockTerminator::<
            { OperationT::<CheckMaglevTypeOp>::turboshaft_opcode_683e6 },
        >() {
            return og_index;
        }
        let reps = CheckMaglevTypeOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckMapsOp_8082(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckMapsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckMapsContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckMapsOp_ref_6f023(&mut UniformReducerAdapter_fa3e_ReduceCheckMapsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckMapsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckMapsOp>::IsBlockTerminator::<{ OperationT::<CheckMapsOp>::turboshaft_opcode_21f9e }>() {
            return og_index;
        }
        let reps = CheckMapsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5787(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckTurboshaftTypeOfOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckTurboshaftTypeOfContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckTurboshaftTypeOfOp_ref_b1eb1(&mut UniformReducerAdapter_fa3e_ReduceCheckTurboshaftTypeOfContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckTurboshaftTypeOfOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckTurboshaftTypeOfOp>::IsBlockTerminator::<
            { OperationT::<CheckTurboshaftTypeOfOp>::turboshaft_opcode_22ddb },
        >() {
            return og_index;
        }
        let reps = CheckTurboshaftTypeOfOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CheckedClosureOp_bdf3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CheckedClosureOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckedClosureContinuation::turboshaft_ReduceInputGraph_OpIndex_CheckedClosureOp_ref_41ae4(&mut UniformReducerAdapter_fa3e_ReduceCheckedClosureContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckedClosureOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CheckedClosureOp>::IsBlockTerminator::<
            { OperationT::<CheckedClosureOp>::turboshaft_opcode_08985 },
        >() {
            return og_index;
        }
        let reps = CheckedClosureOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CommentOp_178e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CommentOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCommentContinuation::turboshaft_ReduceInputGraph_OpIndex_CommentOp_ref_cd30f(&mut UniformReducerAdapter_fa3e_ReduceCommentContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CommentOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CommentOp>::IsBlockTerminator::<{ OperationT::<CommentOp>::turboshaft_opcode_f43e5 }>() {
            return og_index;
        }
        let reps = CommentOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_CompareMapsOp_8b6b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const CompareMapsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceCompareMapsContinuation::turboshaft_ReduceInputGraph_OpIndex_CompareMapsOp_ref_a40a9(&mut UniformReducerAdapter_fa3e_ReduceCompareMapsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CompareMapsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<CompareMapsOp>::IsBlockTerminator::<{ OperationT::<CompareMapsOp>::turboshaft_opcode_31e13 }>()
        {
            return og_index;
        }
        let reps = CompareMapsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ComparisonOp_baef(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ComparisonOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceComparisonContinuation::turboshaft_ReduceInputGraph_OpIndex_ComparisonOp_ref_92872(&mut UniformReducerAdapter_fa3e_ReduceComparisonContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ComparisonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ComparisonOp>::IsBlockTerminator::<{ OperationT::<ComparisonOp>::turboshaft_opcode_3c93f }>() {
            return og_index;
        }
        let reps = ComparisonOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConstantOp_4160(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConstantOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_ConstantOp_ref_f9351(&mut UniformReducerAdapter_fa3e_ReduceConstantContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        // Constants are constant by definition, so asserting their types doesn't
        // seem super useful. Additionally, they can appear before Parameters in
        // the graph, which leads to issues because asserting their types requires
        // inserting a Call in the graph, which can overwrite the value of
        // Parameters.
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b126(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToObjectOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToObjectContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToObjectOp_ref_7aec2(&mut UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToObjectContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertJSPrimitiveToObjectOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertJSPrimitiveToObjectOp>::IsBlockTerminator::<
            { OperationT::<ConvertJSPrimitiveToObjectOp>::turboshaft_opcode_10ddd },
        >() {
            return og_index;
        }
        let reps = ConvertJSPrimitiveToObjectOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4be2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOp_ref_3c646(&mut UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertJSPrimitiveToUntaggedOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertJSPrimitiveToUntaggedOp>::IsBlockTerminator::<
            { OperationT::<ConvertJSPrimitiveToUntaggedOp>::turboshaft_opcode_f85d6 },
        >() {
            return og_index;
        }
        let reps = ConvertJSPrimitiveToUntaggedOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8f78(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertJSPrimitiveToUntaggedOrDeoptOp_r_66501(&mut UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_f8c1(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::IsBlockTerminator::<
            { OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::turboshaft_opcode_fd154 },
        >() {
            return og_index;
        }
        let reps = ConvertJSPrimitiveToUntaggedOrDeoptOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ConvertOp_46e1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertOp_ref_940da(&mut UniformReducerAdapter_fa3e_ReduceConvertContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertOp>::IsBlockTerminator::<{ OperationT::<ConvertOp>::turboshaft_opcode_5e72d }>() {
            return og_index;
        }
        let reps = ConvertOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_bd10(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertUntaggedToJSPrimitiveOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertUntaggedToJSPrimitiveContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertUntaggedToJSPrimitiveOp_ref_19113(&mut UniformReducerAdapter_fa3e_ReduceConvertUntaggedToJSPrimitiveContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertUntaggedToJSPrimitiveOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertUntaggedToJSPrimitiveOp>::IsBlockTerminator::<
            { OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_opcode_dda99 },
        >() {
            return og_index;
        }
        let reps = ConvertUntaggedToJSPrimitiveOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9776(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ConvertWordToSmiOrDeoptOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertWordToSmiOrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_ConvertWordToSmiOrDeoptOp_ref_c72dd(&mut UniformReducerAdapter_fa3e_ReduceConvertWordToSmiOrDeoptContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertWordToSmiOrDeoptOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ConvertWordToSmiOrDeoptOp>::IsBlockTerminator::<
            { OperationT::<ConvertWordToSmiOrDeoptOp>::turboshaft_opcode_ffcd2 },
        >() {
            return og_index;
        }
        let reps = ConvertWordToSmiOrDeoptOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeadOp_ReduceDeadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeadOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceDeadContinuation::turboshaft_ReduceInputGraph_OpIndex_DeadOp_ref_143c4(
                &mut UniformReducerAdapter_fa3e_ReduceDeadContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DeadOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DeadOp>::IsBlockTerminator::<{ OperationT::<DeadOp>::turboshaft_opcode_72616 }>() {
            return og_index;
        }
        let reps = DeadOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugBreakOp_ca8b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugBreakOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceDebugBreakContinuation::turboshaft_ReduceInputGraph_OpIndex_DebugBreakOp_ref_03515(&mut UniformReducerAdapter_fa3e_ReduceDebugBreakContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DebugBreakOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DebugBreakOp>::IsBlockTerminator::<{ OperationT::<DebugBreakOp>::turboshaft_opcode_a6b98 }>() {
            return og_index;
        }
        let reps = DebugBreakOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DebugPrintOp_0d2e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DebugPrintOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceDebugPrintContinuation::turboshaft_ReduceInputGraph_OpIndex_DebugPrintOp_ref_25381(&mut UniformReducerAdapter_fa3e_ReduceDebugPrintContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DebugPrintOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DebugPrintOp>::IsBlockTerminator::<{ OperationT::<DebugPrintOp>::turboshaft_opcode_b78b9 }>() {
            return og_index;
        }
        let reps = DebugPrintOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeIfOp_7403(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeIfOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceDeoptimizeIfContinuation::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeIfOp_ref_094a5(&mut UniformReducerAdapter_fa3e_ReduceDeoptimizeIfContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DeoptimizeIfOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DeoptimizeIfOp>::IsBlockTerminator::<{ OperationT::<DeoptimizeIfOp>::turboshaft_opcode_2ee64 }>(
        ) {
            return og_index;
        }
        let reps = DeoptimizeIfOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DeoptimizeOp_3768(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DeoptimizeOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceDeoptimizeContinuation::turboshaft_ReduceInputGraph_OpIndex_DeoptimizeOp_ref_ebd34(&mut UniformReducerAdapter_fa3e_ReduceDeoptimizeContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DeoptimizeOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DeoptimizeOp>::IsBlockTerminator::<{ OperationT::<DeoptimizeOp>::turboshaft_opcode_6af47 }>() {
            return og_index;
        }
        let reps = DeoptimizeOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_DidntThrowOp_49c0(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DidntThrowOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceDidntThrowContinuation::turboshaft_ReduceInputGraph_OpIndex_DidntThrowOp_ref_e9157(&mut UniformReducerAdapter_fa3e_ReduceDidntThrowContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DidntThrowOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DidntThrowOp>::IsBlockTerminator::<{ OperationT::<DidntThrowOp>::turboshaft_opcode_2ed47 }>() {
            return og_index;
        }
        let reps = DidntThrowOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c072(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const DoubleArrayMinMaxOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceDoubleArrayMinMaxContinuation::turboshaft_ReduceInputGraph_OpIndex_DoubleArrayMinMaxOp_ref_2482d(&mut UniformReducerAdapter_fa3e_ReduceDoubleArrayMinMaxContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DoubleArrayMinMaxOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<DoubleArrayMinMaxOp>::IsBlockTerminator::<
            { OperationT::<DoubleArrayMinMaxOp>::turboshaft_opcode_679dc },
        >() {
            return og_index;
        }
        let reps = DoubleArrayMinMaxOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2d8c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const EnsureWritableFastElementsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceEnsureWritableFastElementsContinuation::turboshaft_ReduceInputGraph_OpIndex_EnsureWritableFastElementsOp_ref_480c0(&mut UniformReducerAdapter_fa3e_ReduceEnsureWritableFastElementsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_EnsureWritableFastElementsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<EnsureWritableFastElementsOp>::IsBlockTerminator::<
            { OperationT::<EnsureWritableFastElementsOp>::turboshaft_opcode_0d3ce },
        >() {
            return og_index;
        }
        let reps = EnsureWritableFastElementsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3ef6(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ExternConvertAnyOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceExternConvertAnyContinuation::turboshaft_ReduceInputGraph_OpIndex_ExternConvertAnyOp_ref_f387b(&mut UniformReducerAdapter_fa3e_ReduceExternConvertAnyContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ExternConvertAnyOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ExternConvertAnyOp>::IsBlockTerminator::<
            { OperationT::<ExternConvertAnyOp>::turboshaft_opcode_13ab8 },
        >() {
            return og_index;
        }
        let reps = ExternConvertAnyOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FastApiCallOp_8a83(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FastApiCallOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFastApiCallContinuation::turboshaft_ReduceInputGraph_OpIndex_FastApiCallOp_ref_b17b0(&mut UniformReducerAdapter_fa3e_ReduceFastApiCallContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FastApiCallOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FastApiCallOp>::IsBlockTerminator::<{ OperationT::<FastApiCallOp>::turboshaft_opcode_11cc3 }>()
        {
            return og_index;
        }
        let reps = FastApiCallOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_956e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FindOrderedHashEntryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFindOrderedHashEntryContinuation::turboshaft_ReduceInputGraph_OpIndex_FindOrderedHashEntryOp_ref_2981e(&mut UniformReducerAdapter_fa3e_ReduceFindOrderedHashEntryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FindOrderedHashEntryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FindOrderedHashEntryOp>::IsBlockTerminator::<
            { OperationT::<FindOrderedHashEntryOp>::turboshaft_opcode_f4a8c },
        >() {
            return og_index;
        }
        let reps = FindOrderedHashEntryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7813(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Float64SameValueOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFloat64SameValueContinuation::turboshaft_ReduceInputGraph_OpIndex_Float64SameValueOp_ref_b52fb(&mut UniformReducerAdapter_fa3e_ReduceFloat64SameValueContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Float64SameValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Float64SameValueOp>::IsBlockTerminator::<
            { OperationT::<Float64SameValueOp>::turboshaft_opcode_47408 },
        >() {
            return og_index;
        }
        let reps = Float64SameValueOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatBinopOp_ae2f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatBinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFloatBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_FloatBinopOp_ref_71417(&mut UniformReducerAdapter_fa3e_ReduceFloatBinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FloatBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FloatBinopOp>::IsBlockTerminator::<{ OperationT::<FloatBinopOp>::turboshaft_opcode_573f2 }>() {
            return og_index;
        }
        let reps = FloatBinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatIsOp_3aee(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatIsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFloatIsContinuation::turboshaft_ReduceInputGraph_OpIndex_FloatIsOp_ref_f3334(&mut UniformReducerAdapter_fa3e_ReduceFloatIsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FloatIsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FloatIsOp>::IsBlockTerminator::<{ OperationT::<FloatIsOp>::turboshaft_opcode_d518b }>() {
            return og_index;
        }
        let reps = FloatIsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FloatUnaryOp_f416(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FloatUnaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFloatUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_FloatUnaryOp_ref_a9992(&mut UniformReducerAdapter_fa3e_ReduceFloatUnaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FloatUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FloatUnaryOp>::IsBlockTerminator::<{ OperationT::<FloatUnaryOp>::turboshaft_opcode_fd8f8 }>() {
            return og_index;
        }
        let reps = FloatUnaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameConstantOp_dc9a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameConstantOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFrameConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_FrameConstantOp_ref_c96d2(&mut UniformReducerAdapter_fa3e_ReduceFrameConstantContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FrameConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FrameConstantOp>::IsBlockTerminator::<{ OperationT::<FrameConstantOp>::turboshaft_opcode_e96f9 }>(
        ) {
            return og_index;
        }
        let reps = FrameConstantOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_FrameStateOp_73c5(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const FrameStateOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceFrameStateContinuation::turboshaft_ReduceInputGraph_OpIndex_FrameStateOp_ref_34bda(&mut UniformReducerAdapter_fa3e_ReduceFrameStateContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FrameStateOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<FrameStateOp>::IsBlockTerminator::<{ OperationT::<FrameStateOp>::turboshaft_opcode_3cb91 }>() {
            return og_index;
        }
        let reps = FrameStateOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericBinopOp_7ad7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericBinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceGenericBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_GenericBinopOp_ref_23cbf(&mut UniformReducerAdapter_fa3e_ReduceGenericBinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GenericBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GenericBinopOp>::IsBlockTerminator::<{ OperationT::<GenericBinopOp>::turboshaft_opcode_73cfa }>(
        ) {
            return og_index;
        }
        let reps = GenericBinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GenericUnopOp_ad01(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GenericUnopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceGenericUnopContinuation::turboshaft_ReduceInputGraph_OpIndex_GenericUnopOp_ref_39203(&mut UniformReducerAdapter_fa3e_ReduceGenericUnopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GenericUnopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GenericUnopOp>::IsBlockTerminator::<{ OperationT::<GenericUnopOp>::turboshaft_opcode_f04d8 }>()
        {
            return og_index;
        }
        let reps = GenericUnopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_65de(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceGetContinuationPreservedEmbedderDataContinuation::turboshaft_ReduceInputGraph_OpIndex_GetContinuationPreservedEmbedderDataOp__4918a(&mut UniformReducerAdapter_fa3e_ReduceGetContinuationPreservedEmbedderDataContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_c244(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GetContinuationPreservedEmbedderDataOp>::IsBlockTerminator::<
            { OperationT::<GetContinuationPreservedEmbedderDataOp>::turboshaft_opcode_47a7f },
        >() {
            return og_index;
        }
        let reps = GetContinuationPreservedEmbedderDataOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalGetOp_c915(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalGetOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceGlobalGetContinuation::turboshaft_ReduceInputGraph_OpIndex_GlobalGetOp_ref_53527(&mut UniformReducerAdapter_fa3e_ReduceGlobalGetContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GlobalGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GlobalGetOp>::IsBlockTerminator::<{ OperationT::<GlobalGetOp>::turboshaft_opcode_25143 }>() {
            return og_index;
        }
        let reps = GlobalGetOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GlobalSetOp_6a74(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GlobalSetOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceGlobalSetContinuation::turboshaft_ReduceInputGraph_OpIndex_GlobalSetOp_ref_5fb1d(&mut UniformReducerAdapter_fa3e_ReduceGlobalSetContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GlobalSetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GlobalSetOp>::IsBlockTerminator::<{ OperationT::<GlobalSetOp>::turboshaft_opcode_5ba32 }>() {
            return og_index;
        }
        let reps = GlobalSetOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_GotoOp_ReduceGotoContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const GotoOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceGotoContinuation::turboshaft_ReduceInputGraph_OpIndex_GotoOp_ref_583d7(
                &mut UniformReducerAdapter_fa3e_ReduceGotoContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GotoOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<GotoOp>::IsBlockTerminator::<{ OperationT::<GotoOp>::turboshaft_opcode_ae64e }>() {
            return og_index;
        }
        let reps = GotoOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsNullOp_9a17(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsNullOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceIsNullContinuation::turboshaft_ReduceInputGraph_OpIndex_IsNullOp_ref_effa6(
                &mut UniformReducerAdapter_fa3e_ReduceIsNullContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_IsNullOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<IsNullOp>::IsBlockTerminator::<{ OperationT::<IsNullOp>::turboshaft_opcode_01788 }>() {
            return og_index;
        }
        let reps = IsNullOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_IsRootConstantOp_389f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const IsRootConstantOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceIsRootConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_IsRootConstantOp_ref_db741(&mut UniformReducerAdapter_fa3e_ReduceIsRootConstantContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_IsRootConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<IsRootConstantOp>::IsBlockTerminator::<
            { OperationT::<IsRootConstantOp>::turboshaft_opcode_ebd69 },
        >() {
            return og_index;
        }
        let reps = IsRootConstantOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_JSStackCheckOp_d05a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const JSStackCheckOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceJSStackCheckContinuation::turboshaft_ReduceInputGraph_OpIndex_JSStackCheckOp_ref_5057a(&mut UniformReducerAdapter_fa3e_ReduceJSStackCheckContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_JSStackCheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<JSStackCheckOp>::IsBlockTerminator::<{ OperationT::<JSStackCheckOp>::turboshaft_opcode_7a8db }>(
        ) {
            return og_index;
        }
        let reps = JSStackCheckOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_cc1a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDataViewElementOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadDataViewElementContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadDataViewElementOp_ref_e14ff(&mut UniformReducerAdapter_fa3e_ReduceLoadDataViewElementContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadDataViewElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadDataViewElementOp>::IsBlockTerminator::<
            { OperationT::<LoadDataViewElementOp>::turboshaft_opcode_e7c09 },
        >() {
            return og_index;
        }
        let reps = LoadDataViewElementOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ec8c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadDictionaryFieldOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadDictionaryFieldContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadDictionaryFieldOp_ref_d5422(&mut UniformReducerAdapter_fa3e_ReduceLoadDictionaryFieldContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadDictionaryFieldOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadDictionaryFieldOp>::IsBlockTerminator::<
            { OperationT::<LoadDictionaryFieldOp>::turboshaft_opcode_92e35 },
        >() {
            return og_index;
        }
        let reps = LoadDictionaryFieldOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1cb8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadExternalPointerOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadExternalPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadExternalPointerOp_ref_4ac7c(&mut UniformReducerAdapter_fa3e_ReduceLoadExternalPointerContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadExternalPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadExternalPointerOp>::IsBlockTerminator::<
            { OperationT::<LoadExternalPointerOp>::turboshaft_opcode_8ad49 },
        >() {
            return og_index;
        }
        let reps = LoadExternalPointerOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1826(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadFieldByIndexOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadFieldByIndexContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadFieldByIndexOp_ref_06beb(&mut UniformReducerAdapter_fa3e_ReduceLoadFieldByIndexContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadFieldByIndexOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadFieldByIndexOp>::IsBlockTerminator::<
            { OperationT::<LoadFieldByIndexOp>::turboshaft_opcode_df1b9 },
        >() {
            return og_index;
        }
        let reps = LoadFieldByIndexOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadMessageOp_96fd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadMessageOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadMessageContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadMessageOp_ref_ab665(&mut UniformReducerAdapter_fa3e_ReduceLoadMessageContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadMessageOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadMessageOp>::IsBlockTerminator::<{ OperationT::<LoadMessageOp>::turboshaft_opcode_5456d }>()
        {
            return og_index;
        }
        let reps = LoadMessageOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_LoadOp_ReduceLoadContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceLoadContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadOp_ref_30d9f(
                &mut UniformReducerAdapter_fa3e_ReduceLoadContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadOp>::IsBlockTerminator::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>() {
            return og_index;
        }
        let reps = LoadOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ddf6(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadRootRegisterOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadRootRegisterContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadRootRegisterOp_ref_a314b(&mut UniformReducerAdapter_fa3e_ReduceLoadRootRegisterContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        // LoadRootRegister is a bit special and should never be materialized,
        // hence we cannot assert its type.
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a3bc(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackArgumentOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadStackArgumentContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadStackArgumentOp_ref_ec4e0(&mut UniformReducerAdapter_fa3e_ReduceLoadStackArgumentContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadStackArgumentOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadStackArgumentOp>::IsBlockTerminator::<
            { OperationT::<LoadStackArgumentOp>::turboshaft_opcode_b030f },
        >() {
            return og_index;
        }
        let reps = LoadStackArgumentOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5e42(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadStackPointerOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadStackPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadStackPointerOp_ref_d8e8e(&mut UniformReducerAdapter_fa3e_ReduceLoadStackPointerContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadStackPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadStackPointerOp>::IsBlockTerminator::<
            { OperationT::<LoadStackPointerOp>::turboshaft_opcode_97a0e },
        >() {
            return og_index;
        }
        let reps = LoadStackPointerOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_effa(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTrustedPointerOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadTrustedPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadTrustedPointerOp_ref_764ec(&mut UniformReducerAdapter_fa3e_ReduceLoadTrustedPointerContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadTrustedPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadTrustedPointerOp>::IsBlockTerminator::<
            { OperationT::<LoadTrustedPointerOp>::turboshaft_opcode_b729a },
        >() {
            return og_index;
        }
        let reps = LoadTrustedPointerOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6326(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const LoadTypedElementOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadTypedElementContinuation::turboshaft_ReduceInputGraph_OpIndex_LoadTypedElementOp_ref_b1379(&mut UniformReducerAdapter_fa3e_ReduceLoadTypedElementContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadTypedElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<LoadTypedElementOp>::IsBlockTerminator::<
            { OperationT::<LoadTypedElementOp>::turboshaft_opcode_5f16a },
        >() {
            return og_index;
        }
        let reps = LoadTypedElementOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_48e4(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MajorGCForCompilerTestingOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceMajorGCForCompilerTestingContinuation::turboshaft_ReduceInputGraph_OpIndex_MajorGCForCompilerTestingOp_ref_b8cba(&mut UniformReducerAdapter_fa3e_ReduceMajorGCForCompilerTestingContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MajorGCForCompilerTestingOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MajorGCForCompilerTestingOp>::IsBlockTerminator::<
            { OperationT::<MajorGCForCompilerTestingOp>::turboshaft_opcode_d9497 },
        >() {
            return og_index;
        }
        let reps = MajorGCForCompilerTestingOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MakeTupleOp_f6ca(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MakeTupleOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceMakeTupleContinuation::turboshaft_ReduceInputGraph_OpIndex_MakeTupleOp_ref_53304(&mut UniformReducerAdapter_fa3e_ReduceMakeTupleContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MakeTupleOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MakeTupleOp>::IsBlockTerminator::<{ OperationT::<MakeTupleOp>::turboshaft_opcode_59994 }>() {
            return og_index;
        }
        let reps = MakeTupleOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_08c2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MaybeGrowFastElementsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceMaybeGrowFastElementsContinuation::turboshaft_ReduceInputGraph_OpIndex_MaybeGrowFastElementsOp_ref_d8539(&mut UniformReducerAdapter_fa3e_ReduceMaybeGrowFastElementsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MaybeGrowFastElementsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MaybeGrowFastElementsOp>::IsBlockTerminator::<
            { OperationT::<MaybeGrowFastElementsOp>::turboshaft_opcode_bdf1e },
        >() {
            return og_index;
        }
        let reps = MaybeGrowFastElementsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryBarrierOp_5a98(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryBarrierOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceMemoryBarrierContinuation::turboshaft_ReduceInputGraph_OpIndex_MemoryBarrierOp_ref_8b019(&mut UniformReducerAdapter_fa3e_ReduceMemoryBarrierContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MemoryBarrierOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MemoryBarrierOp>::IsBlockTerminator::<{ OperationT::<MemoryBarrierOp>::turboshaft_opcode_7f9be }>(
        ) {
            return og_index;
        }
        let reps = MemoryBarrierOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryCopyOp_fcd2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryCopyOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceMemoryCopyContinuation::turboshaft_ReduceInputGraph_OpIndex_MemoryCopyOp_ref_3cbeb(&mut UniformReducerAdapter_fa3e_ReduceMemoryCopyContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MemoryCopyOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MemoryCopyOp>::IsBlockTerminator::<{ OperationT::<MemoryCopyOp>::turboshaft_opcode_650ef }>() {
            return og_index;
        }
        let reps = MemoryCopyOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_MemoryFillOp_b85b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const MemoryFillOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceMemoryFillContinuation::turboshaft_ReduceInputGraph_OpIndex_MemoryFillOp_ref_1ee44(&mut UniformReducerAdapter_fa3e_ReduceMemoryFillContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MemoryFillOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<MemoryFillOp>::IsBlockTerminator::<{ OperationT::<MemoryFillOp>::turboshaft_opcode_165c6 }>() {
            return og_index;
        }
        let reps = MemoryFillOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4f9b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArgumentsElementsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceNewArgumentsElementsContinuation::turboshaft_ReduceInputGraph_OpIndex_NewArgumentsElementsOp_ref_5db05(&mut UniformReducerAdapter_fa3e_ReduceNewArgumentsElementsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_NewArgumentsElementsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NewArgumentsElementsOp>::IsBlockTerminator::<
            { OperationT::<NewArgumentsElementsOp>::turboshaft_opcode_875ae },
        >() {
            return og_index;
        }
        let reps = NewArgumentsElementsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewArrayOp_ddf7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewArrayOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceNewArrayContinuation::turboshaft_ReduceInputGraph_OpIndex_NewArrayOp_ref_bdd2b(&mut UniformReducerAdapter_fa3e_ReduceNewArrayContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_NewArrayOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NewArrayOp>::IsBlockTerminator::<{ OperationT::<NewArrayOp>::turboshaft_opcode_dbaca }>() {
            return og_index;
        }
        let reps = NewArrayOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NewConsStringOp_6f16(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NewConsStringOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceNewConsStringContinuation::turboshaft_ReduceInputGraph_OpIndex_NewConsStringOp_ref_2fdee(&mut UniformReducerAdapter_fa3e_ReduceNewConsStringContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_NewConsStringOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NewConsStringOp>::IsBlockTerminator::<{ OperationT::<NewConsStringOp>::turboshaft_opcode_56986 }>(
        ) {
            return og_index;
        }
        let reps = NewConsStringOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_NullOp_ReduceNullContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const NullOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceNullContinuation::turboshaft_ReduceInputGraph_OpIndex_NullOp_ref_9384a(
                &mut UniformReducerAdapter_fa3e_ReduceNullContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_NullOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<NullOp>::IsBlockTerminator::<{ OperationT::<NullOp>::turboshaft_opcode_6e898 }>() {
            return og_index;
        }
        let reps = NullOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_3c7d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsNumericValueOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceObjectIsNumericValueContinuation::turboshaft_ReduceInputGraph_OpIndex_ObjectIsNumericValueOp_ref_24871(&mut UniformReducerAdapter_fa3e_ReduceObjectIsNumericValueContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ObjectIsNumericValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ObjectIsNumericValueOp>::IsBlockTerminator::<
            { OperationT::<ObjectIsNumericValueOp>::turboshaft_opcode_0c6e9 },
        >() {
            return og_index;
        }
        let reps = ObjectIsNumericValueOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ObjectIsOp_7e28(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ObjectIsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceObjectIsContinuation::turboshaft_ReduceInputGraph_OpIndex_ObjectIsOp_ref_38ebf(&mut UniformReducerAdapter_fa3e_ReduceObjectIsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ObjectIsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ObjectIsOp>::IsBlockTerminator::<{ OperationT::<ObjectIsOp>::turboshaft_opcode_8ecbb }>() {
            return og_index;
        }
        let reps = ObjectIsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_OsrValueOp_b367(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OsrValueOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceOsrValueContinuation::turboshaft_ReduceInputGraph_OpIndex_OsrValueOp_ref_60c2d(&mut UniformReducerAdapter_fa3e_ReduceOsrValueContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_OsrValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<OsrValueOp>::IsBlockTerminator::<{ OperationT::<OsrValueOp>::turboshaft_opcode_72ab8 }>() {
            return og_index;
        }
        let reps = OsrValueOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ec68(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedBinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceOverflowCheckedBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedBinopOp_ref_afbce(&mut UniformReducerAdapter_fa3e_ReduceOverflowCheckedBinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_OverflowCheckedBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<OverflowCheckedBinopOp>::IsBlockTerminator::<
            { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 },
        >() {
            return og_index;
        }
        let reps = OverflowCheckedBinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a3f9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const OverflowCheckedUnaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceOverflowCheckedUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_OverflowCheckedUnaryOp_ref_51e10(&mut UniformReducerAdapter_fa3e_ReduceOverflowCheckedUnaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_OverflowCheckedUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<OverflowCheckedUnaryOp>::IsBlockTerminator::<
            { OperationT::<OverflowCheckedUnaryOp>::turboshaft_opcode_762a8 },
        >() {
            return og_index;
        }
        let reps = OverflowCheckedUnaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ParameterOp_b5f8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ParameterOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceParameterContinuation::turboshaft_ReduceInputGraph_OpIndex_ParameterOp_ref_8864c(&mut UniformReducerAdapter_fa3e_ReduceParameterContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ParameterOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ParameterOp>::IsBlockTerminator::<{ OperationT::<ParameterOp>::turboshaft_opcode_89d2a }>() {
            return og_index;
        }
        let reps = ParameterOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PauseOp_ReducePauseContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PauseOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReducePauseContinuation::turboshaft_ReduceInputGraph_OpIndex_PauseOp_ref_74193(
                &mut UniformReducerAdapter_fa3e_ReducePauseContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_PauseOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PauseOp>::IsBlockTerminator::<{ OperationT::<PauseOp>::turboshaft_opcode_6825f }>() {
            return og_index;
        }
        let reps = PauseOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PendingLoopPhiOp_6cea(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PendingLoopPhiOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReducePendingLoopPhiContinuation::turboshaft_ReduceInputGraph_OpIndex_PendingLoopPhiOp_ref_f3abd(&mut UniformReducerAdapter_fa3e_ReducePendingLoopPhiContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_PendingLoopPhiOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PendingLoopPhiOp>::IsBlockTerminator::<
            { OperationT::<PendingLoopPhiOp>::turboshaft_opcode_c4b0e },
        >() {
            return og_index;
        }
        let reps = PendingLoopPhiOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PhiOp_ReducePhiContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PhiOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReducePhiContinuation::turboshaft_ReduceInputGraph_OpIndex_PhiOp_ref_b8a38(
                &mut UniformReducerAdapter_fa3e_ReducePhiContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_PhiOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PhiOp>::IsBlockTerminator::<{ OperationT::<PhiOp>::turboshaft_opcode_bc690 }>() {
            return og_index;
        }
        let reps = PhiOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_PrepareForLoopOp_4168(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const PrepareForLoopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReducePrepareForLoopContinuation::turboshaft_ReduceInputGraph_OpIndex_PrepareForLoopOp_ref_96a6c(&mut UniformReducerAdapter_fa3e_ReducePrepareForLoopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_PrepareForLoopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<PrepareForLoopOp>::IsBlockTerminator::<
            { OperationT::<PrepareForLoopOp>::turboshaft_opcode_a5900 },
        >() {
            return og_index;
        }
        let reps = PrepareForLoopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_062c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProcessWasmArgumentOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceProcessWasmArgumentContinuation::turboshaft_ReduceInputGraph_OpIndex_ProcessWasmArgumentOp_ref_82e3d(&mut UniformReducerAdapter_fa3e_ReduceProcessWasmArgumentContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ProcessWasmArgumentOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ProcessWasmArgumentOp>::IsBlockTerminator::<
            { OperationT::<ProcessWasmArgumentOp>::turboshaft_opcode_d6c26 },
        >() {
            return og_index;
        }
        let reps = ProcessWasmArgumentOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ProjectionOp_5d17(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ProjectionOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceProjectionContinuation::turboshaft_ReduceInputGraph_OpIndex_ProjectionOp_ref_7d5b7(&mut UniformReducerAdapter_fa3e_ReduceProjectionContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ProjectionOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ProjectionOp>::IsBlockTerminator::<{ OperationT::<ProjectionOp>::turboshaft_opcode_f33da }>() {
            return og_index;
        }
        let reps = ProjectionOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RetainOp_a5ee(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RetainOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceRetainContinuation::turboshaft_ReduceInputGraph_OpIndex_RetainOp_ref_91b74(
                &mut UniformReducerAdapter_fa3e_ReduceRetainContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_RetainOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RetainOp>::IsBlockTerminator::<{ OperationT::<RetainOp>::turboshaft_opcode_06ce1 }>() {
            return og_index;
        }
        let reps = RetainOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ReturnOp_86f9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ReturnOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceReturnContinuation::turboshaft_ReduceInputGraph_OpIndex_ReturnOp_ref_5925e(
                &mut UniformReducerAdapter_fa3e_ReduceReturnContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ReturnOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ReturnOp>::IsBlockTerminator::<{ OperationT::<ReturnOp>::turboshaft_opcode_127d9 }>() {
            return og_index;
        }
        let reps = ReturnOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RootConstantOp_5dbe(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RootConstantOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceRootConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_RootConstantOp_ref_d046a(&mut UniformReducerAdapter_fa3e_ReduceRootConstantContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_RootConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RootConstantOp>::IsBlockTerminator::<{ OperationT::<RootConstantOp>::turboshaft_opcode_21b55 }>(
        ) {
            return og_index;
        }
        let reps = RootConstantOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RttCanonOp_add9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RttCanonOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceRttCanonContinuation::turboshaft_ReduceInputGraph_OpIndex_RttCanonOp_ref_b09c9(&mut UniformReducerAdapter_fa3e_ReduceRttCanonContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_RttCanonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RttCanonOp>::IsBlockTerminator::<{ OperationT::<RttCanonOp>::turboshaft_opcode_6232a }>() {
            return og_index;
        }
        let reps = RttCanonOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_RuntimeAbortOp_8c66(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const RuntimeAbortOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceRuntimeAbortContinuation::turboshaft_ReduceInputGraph_OpIndex_RuntimeAbortOp_ref_3df73(&mut UniformReducerAdapter_fa3e_ReduceRuntimeAbortContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_RuntimeAbortOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<RuntimeAbortOp>::IsBlockTerminator::<{ OperationT::<RuntimeAbortOp>::turboshaft_opcode_8c90c }>(
        ) {
            return og_index;
        }
        let reps = RuntimeAbortOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SameValueOp_1d10(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SameValueOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSameValueContinuation::turboshaft_ReduceInputGraph_OpIndex_SameValueOp_ref_c3921(&mut UniformReducerAdapter_fa3e_ReduceSameValueContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SameValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SameValueOp>::IsBlockTerminator::<{ OperationT::<SameValueOp>::turboshaft_opcode_33cff }>() {
            return og_index;
        }
        let reps = SameValueOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SelectOp_84ad(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SelectOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceSelectContinuation::turboshaft_ReduceInputGraph_OpIndex_SelectOp_ref_8d09c(
                &mut UniformReducerAdapter_fa3e_ReduceSelectContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SelectOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SelectOp>::IsBlockTerminator::<{ OperationT::<SelectOp>::turboshaft_opcode_f3805 }>() {
            return og_index;
        }
        let reps = SelectOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a50c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetContinuationPreservedEmbedderDataOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSetContinuationPreservedEmbedderDataContinuation::turboshaft_ReduceInputGraph_OpIndex_SetContinuationPreservedEmbedderDataOp__942cc(&mut UniformReducerAdapter_fa3e_ReduceSetContinuationPreservedEmbedderDataContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_59df(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SetContinuationPreservedEmbedderDataOp>::IsBlockTerminator::<
            { OperationT::<SetContinuationPreservedEmbedderDataOp>::turboshaft_opcode_96b0c },
        >() {
            return og_index;
        }
        let reps = SetContinuationPreservedEmbedderDataOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_af16(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SetStackPointerOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSetStackPointerContinuation::turboshaft_ReduceInputGraph_OpIndex_SetStackPointerOp_ref_7eb51(&mut UniformReducerAdapter_fa3e_ReduceSetStackPointerContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SetStackPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SetStackPointerOp>::IsBlockTerminator::<
            { OperationT::<SetStackPointerOp>::turboshaft_opcode_fd454 },
        >() {
            return og_index;
        }
        let reps = SetStackPointerOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_ShiftOp_ReduceShiftContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ShiftOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceShiftContinuation::turboshaft_ReduceInputGraph_OpIndex_ShiftOp_ref_17ae4(
                &mut UniformReducerAdapter_fa3e_ReduceShiftContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ShiftOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ShiftOp>::IsBlockTerminator::<{ OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 }>() {
            return og_index;
        }
        let reps = ShiftOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128BinopOp_0560(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128BinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128BinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128BinopOp_ref_291f1(&mut UniformReducerAdapter_fa3e_ReduceSimd128BinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128BinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128BinopOp>::IsBlockTerminator::<{ OperationT::<Simd128BinopOp>::turboshaft_opcode_ec625 }>(
        ) {
            return og_index;
        }
        let reps = Simd128BinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7640(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ConstantOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ConstantOp_ref_a0fbf(&mut UniformReducerAdapter_fa3e_ReduceSimd128ConstantContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ConstantOp>::IsBlockTerminator::<
            { OperationT::<Simd128ConstantOp>::turboshaft_opcode_ebac3 },
        >() {
            return og_index;
        }
        let reps = Simd128ConstantOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e388(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ExtractLaneOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ExtractLaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ExtractLaneOp_ref_aaa72(&mut UniformReducerAdapter_fa3e_ReduceSimd128ExtractLaneContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ExtractLaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ExtractLaneOp>::IsBlockTerminator::<
            { OperationT::<Simd128ExtractLaneOp>::turboshaft_opcode_f1368 },
        >() {
            return og_index;
        }
        let reps = Simd128ExtractLaneOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_800f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LaneMemoryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128LaneMemoryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128LaneMemoryOp_ref_f0a51(&mut UniformReducerAdapter_fa3e_ReduceSimd128LaneMemoryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128LaneMemoryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128LaneMemoryOp>::IsBlockTerminator::<
            { OperationT::<Simd128LaneMemoryOp>::turboshaft_opcode_b90c7 },
        >() {
            return og_index;
        }
        let reps = Simd128LaneMemoryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0e3f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadPairDeinterleaveOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128LoadPairDeinterleaveContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadPairDeinterleaveOp_ref_23c21(&mut UniformReducerAdapter_fa3e_ReduceSimd128LoadPairDeinterleaveContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128LoadPairDeinterleaveOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128LoadPairDeinterleaveOp>::IsBlockTerminator::<
            { OperationT::<Simd128LoadPairDeinterleaveOp>::turboshaft_opcode_7db2d },
        >() {
            return og_index;
        }
        let reps = Simd128LoadPairDeinterleaveOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_865f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128LoadTransformOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128LoadTransformContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128LoadTransformOp_ref_626b2(&mut UniformReducerAdapter_fa3e_ReduceSimd128LoadTransformContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128LoadTransformOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128LoadTransformOp>::IsBlockTerminator::<
            { OperationT::<Simd128LoadTransformOp>::turboshaft_opcode_61530 },
        >() {
            return og_index;
        }
        let reps = Simd128LoadTransformOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_319e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128MoveLaneOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128MoveLaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128MoveLaneOp_ref_afd8f(&mut UniformReducerAdapter_fa3e_ReduceSimd128MoveLaneContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128MoveLaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128MoveLaneOp>::IsBlockTerminator::<
            { OperationT::<Simd128MoveLaneOp>::turboshaft_opcode_10dc1 },
        >() {
            return og_index;
        }
        let reps = Simd128MoveLaneOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ReduceOp_54c2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReduceOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ReduceContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ReduceOp_ref_db540(&mut UniformReducerAdapter_fa3e_ReduceSimd128ReduceContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ReduceOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ReduceOp>::IsBlockTerminator::<{ OperationT::<Simd128ReduceOp>::turboshaft_opcode_76ff7 }>(
        ) {
            return og_index;
        }
        let reps = Simd128ReduceOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_d6b9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ReplaceLaneOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ReplaceLaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ReplaceLaneOp_ref_b1e73(&mut UniformReducerAdapter_fa3e_ReduceSimd128ReplaceLaneContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ReplaceLaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ReplaceLaneOp>::IsBlockTerminator::<
            { OperationT::<Simd128ReplaceLaneOp>::turboshaft_opcode_a6495 },
        >() {
            return og_index;
        }
        let reps = Simd128ReplaceLaneOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShiftOp_b20c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShiftOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ShiftContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ShiftOp_ref_17cf0(&mut UniformReducerAdapter_fa3e_ReduceSimd128ShiftContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ShiftOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ShiftOp>::IsBlockTerminator::<{ OperationT::<Simd128ShiftOp>::turboshaft_opcode_0bf5b }>(
        ) {
            return og_index;
        }
        let reps = Simd128ShiftOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128ShuffleOp_28e7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128ShuffleOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ShuffleContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128ShuffleOp_ref_fabbb(&mut UniformReducerAdapter_fa3e_ReduceSimd128ShuffleContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ShuffleOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128ShuffleOp>::IsBlockTerminator::<
            { OperationT::<Simd128ShuffleOp>::turboshaft_opcode_d97ad },
        >() {
            return og_index;
        }
        let reps = Simd128ShuffleOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128SplatOp_90f9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128SplatOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128SplatContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128SplatOp_ref_2fc3a(&mut UniformReducerAdapter_fa3e_ReduceSimd128SplatContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128SplatOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128SplatOp>::IsBlockTerminator::<{ OperationT::<Simd128SplatOp>::turboshaft_opcode_b521e }>(
        ) {
            return og_index;
        }
        let reps = Simd128SplatOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TernaryOp_bdd1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TernaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128TernaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128TernaryOp_ref_708f5(&mut UniformReducerAdapter_fa3e_ReduceSimd128TernaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128TernaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128TernaryOp>::IsBlockTerminator::<
            { OperationT::<Simd128TernaryOp>::turboshaft_opcode_364c8 },
        >() {
            return og_index;
        }
        let reps = Simd128TernaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128TestOp_f11b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128TestOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128TestContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128TestOp_ref_7df21(&mut UniformReducerAdapter_fa3e_ReduceSimd128TestContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128TestOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128TestOp>::IsBlockTerminator::<{ OperationT::<Simd128TestOp>::turboshaft_opcode_accbd }>()
        {
            return og_index;
        }
        let reps = Simd128TestOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd128UnaryOp_fc57(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd128UnaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128UnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd128UnaryOp_ref_de069(&mut UniformReducerAdapter_fa3e_ReduceSimd128UnaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128UnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd128UnaryOp>::IsBlockTerminator::<{ OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 }>(
        ) {
            return og_index;
        }
        let reps = Simd128UnaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256BinopOp_20a6(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256BinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256BinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256BinopOp_ref_fdb17(&mut UniformReducerAdapter_fa3e_ReduceSimd256BinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256BinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256BinopOp>::IsBlockTerminator::<{ OperationT::<Simd256BinopOp>::turboshaft_opcode_a526e }>(
        ) {
            return og_index;
        }
        let reps = Simd256BinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_7e50(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ConstantOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ConstantContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ConstantOp_ref_fb023(&mut UniformReducerAdapter_fa3e_ReduceSimd256ConstantContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ConstantOp>::IsBlockTerminator::<
            { OperationT::<Simd256ConstantOp>::turboshaft_opcode_643fe },
        >() {
            return og_index;
        }
        let reps = Simd256ConstantOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_4d9b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256Extract128LaneOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256Extract128LaneContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256Extract128LaneOp_ref_d3a1c(&mut UniformReducerAdapter_fa3e_ReduceSimd256Extract128LaneContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256Extract128LaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256Extract128LaneOp>::IsBlockTerminator::<
            { OperationT::<Simd256Extract128LaneOp>::turboshaft_opcode_29a01 },
        >() {
            return og_index;
        }
        let reps = Simd256Extract128LaneOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1e19(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256LoadTransformOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256LoadTransformContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256LoadTransformOp_ref_b9ccc(&mut UniformReducerAdapter_fa3e_ReduceSimd256LoadTransformContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256LoadTransformOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256LoadTransformOp>::IsBlockTerminator::<
            { OperationT::<Simd256LoadTransformOp>::turboshaft_opcode_62435 },
        >() {
            return og_index;
        }
        let reps = Simd256LoadTransformOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShiftOp_f1f8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShiftOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ShiftContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ShiftOp_ref_5bea3(&mut UniformReducerAdapter_fa3e_ReduceSimd256ShiftContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ShiftOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ShiftOp>::IsBlockTerminator::<{ OperationT::<Simd256ShiftOp>::turboshaft_opcode_f87f0 }>(
        ) {
            return og_index;
        }
        let reps = Simd256ShiftOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufdOp_fc13(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufdOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ShufdContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufdOp_ref_0015b(&mut UniformReducerAdapter_fa3e_ReduceSimd256ShufdContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ShufdOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ShufdOp>::IsBlockTerminator::<{ OperationT::<Simd256ShufdOp>::turboshaft_opcode_42ef9 }>(
        ) {
            return og_index;
        }
        let reps = Simd256ShufdOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256ShufpsOp_5e32(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256ShufpsOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ShufpsContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256ShufpsOp_ref_06a71(&mut UniformReducerAdapter_fa3e_ReduceSimd256ShufpsContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ShufpsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256ShufpsOp>::IsBlockTerminator::<{ OperationT::<Simd256ShufpsOp>::turboshaft_opcode_a59a8 }>(
        ) {
            return og_index;
        }
        let reps = Simd256ShufpsOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256SplatOp_1ba8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256SplatOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256SplatContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256SplatOp_ref_f8b02(&mut UniformReducerAdapter_fa3e_ReduceSimd256SplatContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256SplatOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256SplatOp>::IsBlockTerminator::<{ OperationT::<Simd256SplatOp>::turboshaft_opcode_54a17 }>(
        ) {
            return og_index;
        }
        let reps = Simd256SplatOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256TernaryOp_8e5d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256TernaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256TernaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256TernaryOp_ref_6b976(&mut UniformReducerAdapter_fa3e_ReduceSimd256TernaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256TernaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256TernaryOp>::IsBlockTerminator::<
            { OperationT::<Simd256TernaryOp>::turboshaft_opcode_03dbf },
        >() {
            return og_index;
        }
        let reps = Simd256TernaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnaryOp_dd43(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256UnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256UnaryOp_ref_10d0f(&mut UniformReducerAdapter_fa3e_ReduceSimd256UnaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256UnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256UnaryOp>::IsBlockTerminator::<{ OperationT::<Simd256UnaryOp>::turboshaft_opcode_06202 }>(
        ) {
            return og_index;
        }
        let reps = Simd256UnaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Simd256UnpackOp_f881(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Simd256UnpackOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256UnpackContinuation::turboshaft_ReduceInputGraph_OpIndex_Simd256UnpackOp_ref_c01db(&mut UniformReducerAdapter_fa3e_ReduceSimd256UnpackContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256UnpackOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Simd256UnpackOp>::IsBlockTerminator::<{ OperationT::<Simd256UnpackOp>::turboshaft_opcode_7a910 }>(
        ) {
            return og_index;
        }
        let reps = Simd256UnpackOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_80bc(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SimdPack128To256Op,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceSimdPack128To256Continuation::turboshaft_ReduceInputGraph_OpIndex_SimdPack128To256Op_ref_ab1d1(&mut UniformReducerAdapter_fa3e_ReduceSimdPack128To256Continuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SimdPack128To256Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SimdPack128To256Op>::IsBlockTerminator::<
            { OperationT::<SimdPack128To256Op>::turboshaft_opcode_c0816 },
        >() {
            return og_index;
        }
        let reps = SimdPack128To256Op::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1ced(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackPointerGreaterThanOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStackPointerGreaterThanContinuation::turboshaft_ReduceInputGraph_OpIndex_StackPointerGreaterThanOp_ref_2679a(&mut UniformReducerAdapter_fa3e_ReduceStackPointerGreaterThanContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StackPointerGreaterThanOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StackPointerGreaterThanOp>::IsBlockTerminator::<
            { OperationT::<StackPointerGreaterThanOp>::turboshaft_opcode_f06c1 },
        >() {
            return og_index;
        }
        let reps = StackPointerGreaterThanOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StackSlotOp_de9d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StackSlotOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStackSlotContinuation::turboshaft_ReduceInputGraph_OpIndex_StackSlotOp_ref_7a117(&mut UniformReducerAdapter_fa3e_ReduceStackSlotContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StackSlotOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StackSlotOp>::IsBlockTerminator::<{ OperationT::<StackSlotOp>::turboshaft_opcode_471a8 }>() {
            return og_index;
        }
        let reps = StackSlotOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StaticAssertOp_750c(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StaticAssertOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStaticAssertContinuation::turboshaft_ReduceInputGraph_OpIndex_StaticAssertOp_ref_f59be(&mut UniformReducerAdapter_fa3e_ReduceStaticAssertContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StaticAssertOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StaticAssertOp>::IsBlockTerminator::<{ OperationT::<StaticAssertOp>::turboshaft_opcode_6849f }>(
        ) {
            return og_index;
        }
        let reps = StaticAssertOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_fa9d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreDataViewElementOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStoreDataViewElementContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreDataViewElementOp_ref_679ab(&mut UniformReducerAdapter_fa3e_ReduceStoreDataViewElementContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StoreDataViewElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreDataViewElementOp>::IsBlockTerminator::<
            { OperationT::<StoreDataViewElementOp>::turboshaft_opcode_2118d },
        >() {
            return og_index;
        }
        let reps = StoreDataViewElementOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreMessageOp_2f18(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreMessageOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStoreMessageContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreMessageOp_ref_20055(&mut UniformReducerAdapter_fa3e_ReduceStoreMessageContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StoreMessageOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreMessageOp>::IsBlockTerminator::<{ OperationT::<StoreMessageOp>::turboshaft_opcode_6e67e }>(
        ) {
            return og_index;
        }
        let reps = StoreMessageOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StoreOp_ReduceStoreContinuation(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceStoreContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreOp_ref_2a2bd(
                &mut UniformReducerAdapter_fa3e_ReduceStoreContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StoreOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreOp>::IsBlockTerminator::<{ OperationT::<StoreOp>::turboshaft_opcode_41cbd }>() {
            return og_index;
        }
        let reps = StoreOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2739(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StoreTypedElementOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStoreTypedElementContinuation::turboshaft_ReduceInputGraph_OpIndex_StoreTypedElementOp_ref_e18e9(&mut UniformReducerAdapter_fa3e_ReduceStoreTypedElementContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StoreTypedElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StoreTypedElementOp>::IsBlockTerminator::<
            { OperationT::<StoreTypedElementOp>::turboshaft_opcode_943a1 },
        >() {
            return og_index;
        }
        let reps = StoreTypedElementOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAsWtf16Op_7751(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAsWtf16Op,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringAsWtf16Continuation::turboshaft_ReduceInputGraph_OpIndex_StringAsWtf16Op_ref_50a3a(&mut UniformReducerAdapter_fa3e_ReduceStringAsWtf16Continuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringAsWtf16Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringAsWtf16Op>::IsBlockTerminator::<{ OperationT::<StringAsWtf16Op>::turboshaft_opcode_00582 }>(
        ) {
            return og_index;
        }
        let reps = StringAsWtf16Op::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringAtOp_b4c2(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringAtOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringAtContinuation::turboshaft_ReduceInputGraph_OpIndex_StringAtOp_ref_fa166(&mut UniformReducerAdapter_fa3e_ReduceStringAtContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringAtOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringAtOp>::IsBlockTerminator::<{ OperationT::<StringAtOp>::turboshaft_opcode_a5230 }>() {
            return og_index;
        }
        let reps = StringAtOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_e3cd(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringComparisonOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringComparisonContinuation::turboshaft_ReduceInputGraph_OpIndex_StringComparisonOp_ref_d8996(&mut UniformReducerAdapter_fa3e_ReduceStringComparisonContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringComparisonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringComparisonOp>::IsBlockTerminator::<
            { OperationT::<StringComparisonOp>::turboshaft_opcode_ca3f7 },
        >() {
            return og_index;
        }
        let reps = StringComparisonOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringConcatOp_acc1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringConcatOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringConcatContinuation::turboshaft_ReduceInputGraph_OpIndex_StringConcatOp_ref_6a292(&mut UniformReducerAdapter_fa3e_ReduceStringConcatContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringConcatOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringConcatOp>::IsBlockTerminator::<{ OperationT::<StringConcatOp>::turboshaft_opcode_30504 }>(
        ) {
            return og_index;
        }
        let reps = StringConcatOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_2d21(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringFromCodePointAtOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringFromCodePointAtContinuation::turboshaft_ReduceInputGraph_OpIndex_StringFromCodePointAtOp_ref_937ca(&mut UniformReducerAdapter_fa3e_ReduceStringFromCodePointAtContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringFromCodePointAtOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringFromCodePointAtOp>::IsBlockTerminator::<
            { OperationT::<StringFromCodePointAtOp>::turboshaft_opcode_e6335 },
        >() {
            return og_index;
        }
        let reps = StringFromCodePointAtOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringIndexOfOp_3eb8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringIndexOfOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringIndexOfContinuation::turboshaft_ReduceInputGraph_OpIndex_StringIndexOfOp_ref_12302(&mut UniformReducerAdapter_fa3e_ReduceStringIndexOfContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringIndexOfOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringIndexOfOp>::IsBlockTerminator::<{ OperationT::<StringIndexOfOp>::turboshaft_opcode_955ad }>(
        ) {
            return og_index;
        }
        let reps = StringIndexOfOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringLengthOp_1795(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLengthOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_StringLengthOp_ref_3985e(&mut UniformReducerAdapter_fa3e_ReduceStringLengthContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringLengthOp>::IsBlockTerminator::<{ OperationT::<StringLengthOp>::turboshaft_opcode_925b8 }>(
        ) {
            return og_index;
        }
        let reps = StringLengthOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_1418(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringLocaleCompareIntlOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringLocaleCompareIntlContinuation::turboshaft_ReduceInputGraph_OpIndex_StringLocaleCompareIntlOp_ref_ebe15(&mut UniformReducerAdapter_fa3e_ReduceStringLocaleCompareIntlContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringLocaleCompareIntlOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringLocaleCompareIntlOp>::IsBlockTerminator::<
            { OperationT::<StringLocaleCompareIntlOp>::turboshaft_opcode_b9a9a },
        >() {
            return og_index;
        }
        let reps = StringLocaleCompareIntlOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c296(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringOrOddballStrictEqualOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringOrOddballStrictEqualContinuation::turboshaft_ReduceInputGraph_OpIndex_StringOrOddballStrictEqualOp_ref_fc793(&mut UniformReducerAdapter_fa3e_ReduceStringOrOddballStrictEqualContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringOrOddballStrictEqualOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringOrOddballStrictEqualOp>::IsBlockTerminator::<
            { OperationT::<StringOrOddballStrictEqualOp>::turboshaft_opcode_aae13 },
        >() {
            return og_index;
        }
        let reps = StringOrOddballStrictEqualOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_6a3e(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringPrepareForGetCodeUnitOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringPrepareForGetCodeUnitContinuation::turboshaft_ReduceInputGraph_OpIndex_StringPrepareForGetCodeUnitOp_ref_a7814(&mut UniformReducerAdapter_fa3e_ReduceStringPrepareForGetCodeUnitContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringPrepareForGetCodeUnitOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringPrepareForGetCodeUnitOp>::IsBlockTerminator::<
            { OperationT::<StringPrepareForGetCodeUnitOp>::turboshaft_opcode_2418d },
        >() {
            return og_index;
        }
        let reps = StringPrepareForGetCodeUnitOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StringSliceOp_f5ac(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSliceOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringSliceContinuation::turboshaft_ReduceInputGraph_OpIndex_StringSliceOp_ref_b358a(&mut UniformReducerAdapter_fa3e_ReduceStringSliceContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringSliceOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringSliceOp>::IsBlockTerminator::<{ OperationT::<StringSliceOp>::turboshaft_opcode_1addb }>()
        {
            return og_index;
        }
        let reps = StringSliceOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_73f9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringSubstringOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringSubstringContinuation::turboshaft_ReduceInputGraph_OpIndex_StringSubstringOp_ref_86d30(&mut UniformReducerAdapter_fa3e_ReduceStringSubstringContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringSubstringOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringSubstringOp>::IsBlockTerminator::<
            { OperationT::<StringSubstringOp>::turboshaft_opcode_fcb53 },
        >() {
            return og_index;
        }
        let reps = StringSubstringOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0cdf(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StringToCaseIntlOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStringToCaseIntlContinuation::turboshaft_ReduceInputGraph_OpIndex_StringToCaseIntlOp_ref_032c1(&mut UniformReducerAdapter_fa3e_ReduceStringToCaseIntlContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringToCaseIntlOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StringToCaseIntlOp>::IsBlockTerminator::<
            { OperationT::<StringToCaseIntlOp>::turboshaft_opcode_ede42 },
        >() {
            return og_index;
        }
        let reps = StringToCaseIntlOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_39ec(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructAtomicRMWOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStructAtomicRMWContinuation::turboshaft_ReduceInputGraph_OpIndex_StructAtomicRMWOp_ref_330c9(&mut UniformReducerAdapter_fa3e_ReduceStructAtomicRMWContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StructAtomicRMWOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StructAtomicRMWOp>::IsBlockTerminator::<
            { OperationT::<StructAtomicRMWOp>::turboshaft_opcode_6fbd4 },
        >() {
            return og_index;
        }
        let reps = StructAtomicRMWOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructGetOp_1f97(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructGetOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStructGetContinuation::turboshaft_ReduceInputGraph_OpIndex_StructGetOp_ref_d9344(&mut UniformReducerAdapter_fa3e_ReduceStructGetContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StructGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StructGetOp>::IsBlockTerminator::<{ OperationT::<StructGetOp>::turboshaft_opcode_9be3e }>() {
            return og_index;
        }
        let reps = StructGetOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_StructSetOp_e326(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const StructSetOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceStructSetContinuation::turboshaft_ReduceInputGraph_OpIndex_StructSetOp_ref_71700(&mut UniformReducerAdapter_fa3e_ReduceStructSetContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StructSetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<StructSetOp>::IsBlockTerminator::<{ OperationT::<StructSetOp>::turboshaft_opcode_84b99 }>() {
            return og_index;
        }
        let reps = StructSetOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_SwitchOp_d421(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const SwitchOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceSwitchContinuation::turboshaft_ReduceInputGraph_OpIndex_SwitchOp_ref_b9805(
                &mut UniformReducerAdapter_fa3e_ReduceSwitchContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SwitchOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<SwitchOp>::IsBlockTerminator::<{ OperationT::<SwitchOp>::turboshaft_opcode_5ec9c }>() {
            return og_index;
        }
        let reps = SwitchOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TaggedBitcastOp_9d29(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TaggedBitcastOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTaggedBitcastContinuation::turboshaft_ReduceInputGraph_OpIndex_TaggedBitcastOp_ref_8a71b(&mut UniformReducerAdapter_fa3e_ReduceTaggedBitcastContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TaggedBitcastOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TaggedBitcastOp>::IsBlockTerminator::<{ OperationT::<TaggedBitcastOp>::turboshaft_opcode_08d20 }>(
        ) {
            return og_index;
        }
        let reps = TaggedBitcastOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TailCallOp_f3b5(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TailCallOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTailCallContinuation::turboshaft_ReduceInputGraph_OpIndex_TailCallOp_ref_ea29c(&mut UniformReducerAdapter_fa3e_ReduceTailCallContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TailCallOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TailCallOp>::IsBlockTerminator::<{ OperationT::<TailCallOp>::turboshaft_opcode_1407a }>() {
            return og_index;
        }
        let reps = TailCallOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_36f6(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const ToNumberOrNumericOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceToNumberOrNumericContinuation::turboshaft_ReduceInputGraph_OpIndex_ToNumberOrNumericOp_ref_481e8(&mut UniformReducerAdapter_fa3e_ReduceToNumberOrNumericContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ToNumberOrNumericOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<ToNumberOrNumericOp>::IsBlockTerminator::<
            { OperationT::<ToNumberOrNumericOp>::turboshaft_opcode_c6886 },
        >() {
            return og_index;
        }
        let reps = ToNumberOrNumericOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_5558(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionAndStoreArrayElementOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTransitionAndStoreArrayElementContinuation::turboshaft_ReduceInputGraph_OpIndex_TransitionAndStoreArrayElementOp_ref_52a72(&mut UniformReducerAdapter_fa3e_ReduceTransitionAndStoreArrayElementContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TransitionAndStoreArrayElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TransitionAndStoreArrayElementOp>::IsBlockTerminator::<
            { OperationT::<TransitionAndStoreArrayElementOp>::turboshaft_opcode_489f8 },
        >() {
            return og_index;
        }
        let reps = TransitionAndStoreArrayElementOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8751(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTransitionElementsKindContinuation::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOp_ref_a5721(&mut UniformReducerAdapter_fa3e_ReduceTransitionElementsKindContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TransitionElementsKindOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TransitionElementsKindOp>::IsBlockTerminator::<
            { OperationT::<TransitionElementsKindOp>::turboshaft_opcode_2bec3 },
        >() {
            return og_index;
        }
        let reps = TransitionElementsKindOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_53f8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TransitionElementsKindOrCheckMapOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTransitionElementsKindOrCheckMapContinuation::turboshaft_ReduceInputGraph_OpIndex_TransitionElementsKindOrCheckMapOp_ref_f1247(&mut UniformReducerAdapter_fa3e_ReduceTransitionElementsKindOrCheckMapContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_5393(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TransitionElementsKindOrCheckMapOp>::IsBlockTerminator::<
            { OperationT::<TransitionElementsKindOrCheckMapOp>::turboshaft_opcode_0c46b },
        >() {
            return og_index;
        }
        let reps = TransitionElementsKindOrCheckMapOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TrapIfOp_1093(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TrapIfOp,
    ) -> OpIndex {
        let og_index =
            UniformReducerAdapter_fa3e_ReduceTrapIfContinuation::turboshaft_ReduceInputGraph_OpIndex_TrapIfOp_ref_96522(
                &mut UniformReducerAdapter_fa3e_ReduceTrapIfContinuation::new(
                    this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TrapIfOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TrapIfOp>::IsBlockTerminator::<{ OperationT::<TrapIfOp>::turboshaft_opcode_4498f }>() {
            return og_index;
        }
        let reps = TrapIfOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_67b1(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToUntaggedOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToUntaggedContinuation::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToUntaggedOp_ref_1f116(&mut UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TruncateJSPrimitiveToUntaggedOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TruncateJSPrimitiveToUntaggedOp>::IsBlockTerminator::<
            { OperationT::<TruncateJSPrimitiveToUntaggedOp>::turboshaft_opcode_513ef },
        >() {
            return og_index;
        }
        let reps = TruncateJSPrimitiveToUntaggedOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_a257(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TruncateJSPrimitiveToWord32OrDeoptOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::turboshaft_ReduceInputGraph_OpIndex_TruncateJSPrimitiveToWord32OrDeoptOp_re_f864f(&mut UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_f07a(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::IsBlockTerminator::<
            { OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::turboshaft_opcode_56974 },
        >() {
            return og_index;
        }
        let reps = TruncateJSPrimitiveToWord32OrDeoptOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_TryChangeOp_4fe7(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TryChangeOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTryChangeContinuation::turboshaft_ReduceInputGraph_OpIndex_TryChangeOp_ref_a013f(&mut UniformReducerAdapter_fa3e_ReduceTryChangeContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TryChangeOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TryChangeOp>::IsBlockTerminator::<{ OperationT::<TryChangeOp>::turboshaft_opcode_5cd88 }>() {
            return og_index;
        }
        let reps = TryChangeOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f0f3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const TypedArrayLengthOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceTypedArrayLengthContinuation::turboshaft_ReduceInputGraph_OpIndex_TypedArrayLengthOp_ref_05335(&mut UniformReducerAdapter_fa3e_ReduceTypedArrayLengthContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TypedArrayLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<TypedArrayLengthOp>::IsBlockTerminator::<
            { OperationT::<TypedArrayLengthOp>::turboshaft_opcode_144f8 },
        >() {
            return og_index;
        }
        let reps = TypedArrayLengthOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_UnreachableOp_d8f3(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const UnreachableOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceUnreachableContinuation::turboshaft_ReduceInputGraph_OpIndex_UnreachableOp_ref_88c2d(&mut UniformReducerAdapter_fa3e_ReduceUnreachableContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_UnreachableOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<UnreachableOp>::IsBlockTerminator::<{ OperationT::<UnreachableOp>::turboshaft_opcode_63d0a }>()
        {
            return og_index;
        }
        let reps = UnreachableOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_b58b(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateArrayOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmAllocateArrayContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateArrayOp_ref_cda04(&mut UniformReducerAdapter_fa3e_ReduceWasmAllocateArrayContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmAllocateArrayOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmAllocateArrayOp>::IsBlockTerminator::<
            { OperationT::<WasmAllocateArrayOp>::turboshaft_opcode_de465 },
        >() {
            return og_index;
        }
        let reps = WasmAllocateArrayOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9420(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmAllocateStructOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmAllocateStructContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmAllocateStructOp_ref_176aa(&mut UniformReducerAdapter_fa3e_ReduceWasmAllocateStructContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmAllocateStructOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmAllocateStructOp>::IsBlockTerminator::<
            { OperationT::<WasmAllocateStructOp>::turboshaft_opcode_40f4f },
        >() {
            return og_index;
        }
        let reps = WasmAllocateStructOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_9fea(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmFXArgBufferOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmFXArgBufferContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmFXArgBufferOp_ref_da217(&mut UniformReducerAdapter_fa3e_ReduceWasmFXArgBufferContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmFXArgBufferOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmFXArgBufferOp>::IsBlockTerminator::<
            { OperationT::<WasmFXArgBufferOp>::turboshaft_opcode_a7282 },
        >() {
            return og_index;
        }
        let reps = WasmFXArgBufferOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_63b9(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmIncCoverageCounterOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmIncCoverageCounterContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmIncCoverageCounterOp_ref_fa4ef(&mut UniformReducerAdapter_fa3e_ReduceWasmIncCoverageCounterContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmIncCoverageCounterOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmIncCoverageCounterOp>::IsBlockTerminator::<
            { OperationT::<WasmIncCoverageCounterOp>::turboshaft_opcode_02914 },
        >() {
            return og_index;
        }
        let reps = WasmIncCoverageCounterOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmRefFuncOp_cd37(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmRefFuncOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmRefFuncContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmRefFuncOp_ref_cae80(&mut UniformReducerAdapter_fa3e_ReduceWasmRefFuncContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmRefFuncOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmRefFuncOp>::IsBlockTerminator::<{ OperationT::<WasmRefFuncOp>::turboshaft_opcode_ebe78 }>()
        {
            return og_index;
        }
        let reps = WasmRefFuncOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmStackCheckOp_ba69(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmStackCheckOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmStackCheckContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmStackCheckOp_ref_44a57(&mut UniformReducerAdapter_fa3e_ReduceWasmStackCheckContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmStackCheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmStackCheckOp>::IsBlockTerminator::<
            { OperationT::<WasmStackCheckOp>::turboshaft_opcode_0f5fd },
        >() {
            return og_index;
        }
        let reps = WasmStackCheckOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTrapOp_ed00(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTrapOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTrapContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTrapOp_ref_1ed19(&mut UniformReducerAdapter_fa3e_ReduceWasmTrapContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTrapOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTrapOp>::IsBlockTerminator::<{ OperationT::<WasmTrapOp>::turboshaft_opcode_56ff0 }>() {
            return og_index;
        }
        let reps = WasmTrapOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_c880(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeAnnotationOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTypeAnnotationContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTypeAnnotationOp_ref_1fc3d(&mut UniformReducerAdapter_fa3e_ReduceWasmTypeAnnotationContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTypeAnnotationOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTypeAnnotationOp>::IsBlockTerminator::<
            { OperationT::<WasmTypeAnnotationOp>::turboshaft_opcode_5a80a },
        >() {
            return og_index;
        }
        let reps = WasmTypeAnnotationOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCastOp_138d(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCastOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTypeCastContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCastOp_ref_93be8(&mut UniformReducerAdapter_fa3e_ReduceWasmTypeCastContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTypeCastOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTypeCastOp>::IsBlockTerminator::<{ OperationT::<WasmTypeCastOp>::turboshaft_opcode_ffc30 }>(
        ) {
            return og_index;
        }
        let reps = WasmTypeCastOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WasmTypeCheckOp_5bfb(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WasmTypeCheckOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTypeCheckContinuation::turboshaft_ReduceInputGraph_OpIndex_WasmTypeCheckOp_ref_48b63(&mut UniformReducerAdapter_fa3e_ReduceWasmTypeCheckContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTypeCheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WasmTypeCheckOp>::IsBlockTerminator::<{ OperationT::<WasmTypeCheckOp>::turboshaft_opcode_d621c }>(
        ) {
            return og_index;
        }
        let reps = WasmTypeCheckOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0415(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WeakCollectionGetOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWeakCollectionGetContinuation::turboshaft_ReduceInputGraph_OpIndex_WeakCollectionGetOp_ref_d3c7e(&mut UniformReducerAdapter_fa3e_ReduceWeakCollectionGetContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WeakCollectionGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WeakCollectionGetOp>::IsBlockTerminator::<
            { OperationT::<WeakCollectionGetOp>::turboshaft_opcode_8e689 },
        >() {
            return og_index;
        }
        let reps = WeakCollectionGetOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_8476(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word32PairBinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWord32PairBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Word32PairBinopOp_ref_398a1(&mut UniformReducerAdapter_fa3e_ReduceWord32PairBinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word32PairBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word32PairBinopOp>::IsBlockTerminator::<
            { OperationT::<Word32PairBinopOp>::turboshaft_opcode_2cd35 },
        >() {
            return og_index;
        }
        let reps = Word32PairBinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64Add3Op_89c8(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64Add3Op,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWord64Add3Continuation::turboshaft_ReduceInputGraph_OpIndex_Word64Add3Op_ref_9ae15(&mut UniformReducerAdapter_fa3e_ReduceWord64Add3Continuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word64Add3Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word64Add3Op>::IsBlockTerminator::<{ OperationT::<Word64Add3Op>::turboshaft_opcode_01726 }>() {
            return og_index;
        }
        let reps = Word64Add3Op::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_f005(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64AddSub128BinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWord64AddSub128BinopContinuation::turboshaft_ReduceInputGraph_OpIndex_Word64AddSub128BinopOp_ref_3fb20(&mut UniformReducerAdapter_fa3e_ReduceWord64AddSub128BinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word64AddSub128BinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word64AddSub128BinopOp>::IsBlockTerminator::<
            { OperationT::<Word64AddSub128BinopOp>::turboshaft_opcode_8c3fb },
        >() {
            return og_index;
        }
        let reps = Word64AddSub128BinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_Word64MulWideOp_d94f(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const Word64MulWideOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWord64MulWideContinuation::turboshaft_ReduceInputGraph_OpIndex_Word64MulWideOp_ref_b26f3(&mut UniformReducerAdapter_fa3e_ReduceWord64MulWideContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word64MulWideOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<Word64MulWideOp>::IsBlockTerminator::<{ OperationT::<Word64MulWideOp>::turboshaft_opcode_7d24a }>(
        ) {
            return og_index;
        }
        let reps = Word64MulWideOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_0d3a(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopDeoptOnOverflowOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWordBinopDeoptOnOverflowContinuation::turboshaft_ReduceInputGraph_OpIndex_WordBinopDeoptOnOverflowOp_ref_546a1(&mut UniformReducerAdapter_fa3e_ReduceWordBinopDeoptOnOverflowContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WordBinopDeoptOnOverflowOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WordBinopDeoptOnOverflowOp>::IsBlockTerminator::<
            { OperationT::<WordBinopDeoptOnOverflowOp>::turboshaft_opcode_787cf },
        >() {
            return og_index;
        }
        let reps = WordBinopDeoptOnOverflowOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordBinopOp_8506(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordBinopOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWordBinopContinuation::turboshaft_ReduceInputGraph_OpIndex_WordBinopOp_ref_e3bf3(&mut UniformReducerAdapter_fa3e_ReduceWordBinopContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WordBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WordBinopOp>::IsBlockTerminator::<{ OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>() {
            return og_index;
        }
        let reps = WordBinopOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_WordUnaryOp_2d24(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const WordUnaryOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceWordUnaryContinuation::turboshaft_ReduceInputGraph_OpIndex_WordUnaryOp_ref_0fb49(&mut UniformReducerAdapter_fa3e_ReduceWordUnaryContinuation::new(this as *mut EmitProjectionReducer<ValueNumberingReducer<TypeInferenceReducer_7c92>>), ig_index, operation);
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WordUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT::<WordUnaryOp>::IsBlockTerminator::<{ OperationT::<WordUnaryOp>::turboshaft_opcode_cde4f }>() {
            return og_index;
        }
        let reps = WordUnaryOp::outputs_rep(operation);
        if reps.size() == 1 {
            let type_ = TypeInferenceReducer_7c92::GetInputGraphType(
                &raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base,
                ig_index,
            );
            Self::InsertTypeAssert(this, *reps.op_index(0), og_index, &raw const type_);
        }
        og_index
    }

    #[inline]
    pub unsafe fn InsertTypeAssert(this: *mut Self, rep: RegisterRepresentation, value: OpIndex, type_: *const Type) {
        if !(*this).type_assertions_allowed_ {
            return;
        }
        if Type::IsNone(type_) {
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_Unreachable_05f46(
                &raw mut (*Self::Asm(this))
                    .base_GraphVisitor_02ab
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
            );
            return;
        }
        if Type::IsAny(type_) {
            // Ignore any typed for now.
            return;
        }
        let GenerateBuiltinCall = AssertTypesReducer_be4f_InsertTypeAssert_Lambda { this_: this };
        match rep.value() {
            0 => {
                rt::local!(actual_value_indices, base_SmallVector_fb147<OpIndex, 6>);
                <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_T_d881b::<
                    { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                >(
                    actual_value_indices,
                    initializer_list::<OpIndex> {
                        __begin_: &[value] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    },
                    rt::zeroed!(allocator<OpIndex>),
                );
                let _actual_value_indices = rt::guard(actual_value_indices);
                {
                    rt::temp!(t_1, base_SmallVector_fb147<OpIndex, 6>);
                    <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_d3893::<
                        { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                        24,
                    >(t_1.p(), actual_value_indices);
                    AssertTypesReducer_be4f_InsertTypeAssert_Lambda::call(
                        &raw const GenerateBuiltinCall,
                        builtin::CheckTurboshaftWord32Type,
                        value,
                        t_1.live(),
                        type_,
                    );
                }
            }
            1 => {
                let value_high = AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_d149a(&raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_cf91a(&raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(value), ConstOrV_Word32_u32::new(32)))).base;
                let value_low = AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_TruncateWord64ToWord32_ConstOrV_Word64_usize_d149a(&raw mut (*Self::Asm(this)).base_GraphVisitor_02ab.base.base.base.base.base.base.base.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(value)).base;
                rt::local!(actual_value_indices, base_SmallVector_fb147<OpIndex, 6>);
                <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_T_d881b::<
                    { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                >(
                    actual_value_indices,
                    initializer_list::<OpIndex> {
                        __begin_: &[value_high, value_low] as *const [OpIndex; 2] as *const OpIndex,
                        __size_: 2,
                    },
                    rt::zeroed!(allocator<OpIndex>),
                );
                let _actual_value_indices_2 = rt::guard(actual_value_indices);
                {
                    rt::temp!(t_2, base_SmallVector_fb147<OpIndex, 6>);
                    <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_d3893::<
                        { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                        24,
                    >(t_2.p(), actual_value_indices);
                    AssertTypesReducer_be4f_InsertTypeAssert_Lambda::call(
                        &raw const GenerateBuiltinCall,
                        builtin::CheckTurboshaftWord64Type,
                        value,
                        t_2.live(),
                        type_,
                    );
                }
            }
            2 => {
                rt::local!(actual_value_indices, base_SmallVector_fb147<OpIndex, 6>);
                <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_T_d881b::<
                    { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                >(
                    actual_value_indices,
                    initializer_list::<OpIndex> {
                        __begin_: &[value] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    },
                    rt::zeroed!(allocator<OpIndex>),
                );
                let _actual_value_indices_3 = rt::guard(actual_value_indices);
                {
                    rt::temp!(t_3, base_SmallVector_fb147<OpIndex, 6>);
                    <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_d3893::<
                        { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                        24,
                    >(t_3.p(), actual_value_indices);
                    AssertTypesReducer_be4f_InsertTypeAssert_Lambda::call(
                        &raw const GenerateBuiltinCall,
                        builtin::CheckTurboshaftFloat32Type,
                        value,
                        t_3.live(),
                        type_,
                    );
                }
            }
            3 => {
                rt::local!(actual_value_indices, base_SmallVector_fb147<OpIndex, 6>);
                <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_T_d881b::<
                    { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                >(
                    actual_value_indices,
                    initializer_list::<OpIndex> {
                        __begin_: &[value] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    },
                    rt::zeroed!(allocator<OpIndex>),
                );
                let _actual_value_indices_4 = rt::guard(actual_value_indices);
                {
                    rt::temp!(t_4, base_SmallVector_fb147<OpIndex, 6>);
                    <base_SmallVector_fb147<OpIndex, 6>>::base_ctor_T_d3893::<
                        { <base_SmallVector_fb147<OpIndex, 6>>::base_kInlineSize_86540 },
                        24,
                    >(t_4.p(), actual_value_indices);
                    AssertTypesReducer_be4f_InsertTypeAssert_Lambda::call(
                        &raw const GenerateBuiltinCall,
                        builtin::CheckTurboshaftFloat64Type,
                        value,
                        t_4.live(),
                        type_,
                    );
                }
            }
            4 | 5 | 6 | 7 => {
                // TODO(nicohartmann@): Handle remaining cases.
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertTypesReducer_be4f_InsertTypeAssert_Lambda {
    pub this_: *mut AssertTypesReducer_be4f,
}

impl AssertTypesReducer_be4f_InsertTypeAssert_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        builtin: Builtin,
        original_value: OpIndex,
        actual_value_indices: *mut base_SmallVector_fb147<OpIndex, 6>,
        type_: *const Type,
    ) {
        let op_id = Smi::FromInt(original_value.id() as i32);
        // Add expected type and operation id.
        let expected_type = Type::AllocateOnHeap(type_, AssertTypesReducer_be4f::factory((*this).this_));
        <base_SmallVector_fb147<OpIndex, 6>>::base_push_back_T_935c9(
            actual_value_indices,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_HeapConstant_T_2471_9c47b::<
                TurboshaftType,
            >(
                &raw mut (*AssertTypesReducer_be4f::Asm((*this).this_))
                    .base_GraphVisitor_02ab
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
                expected_type,
            )
            .base,
        );
        <base_SmallVector_fb147<OpIndex, 6>>::base_push_back_T_935c9(
            actual_value_indices,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_SmiConstant_Tagged_Smi_038d9(
                &raw mut (*AssertTypesReducer_be4f::Asm((*this).this_))
                    .base_GraphVisitor_02ab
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
                op_id,
            )
            .base,
        );
        <base_SmallVector_fb147<OpIndex, 6>>::base_push_back_T_935c9(
            actual_value_indices,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::turboshaft_SmiConstant_Tagged_Smi_038d9(
                &raw mut (*AssertTypesReducer_be4f::Asm((*this).this_))
                    .base_GraphVisitor_02ab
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
                AssertTypesReducer_be4f::NoContextConstant((*this).this_),
            )
            .base,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_f757>>::CallBuiltin_Builtin(
            &raw mut (*AssertTypesReducer_be4f::Asm((*this).this_))
                .base_GraphVisitor_02ab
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
            builtin,
            V::<LazyFrameState>::new_OpIndex(OpIndex::Invalid()),
            base_Vector_02473::<OpIndex>::new_T_usize(
                <base_SmallVector_fb147<OpIndex, 6>>::data(actual_value_indices),
                <base_SmallVector_fb147<OpIndex, 6>>::size(actual_value_indices),
            ),
            StrongAlias::<CanThrowTag, bool>::base_new_T_68e01(false),
            (*(*this).this_).isolate_,
        );
    }
}
