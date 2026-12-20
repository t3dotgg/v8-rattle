// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/assert-types-reducer.h

use crate::builtin_definitions::builtin;
use crate::src::base::small_vector::SmallVector_OpIndex_6;
use crate::src::base::strong_alias::CanThrow;
use crate::src::base::vector::Vector_OpIndex;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterface_2be5, Assembler_GraphVisitor_18f2, EmitProjectionReducer_a3af,
};
use crate::src::compiler::turboshaft::index::{ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex, V_LazyFrameState};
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
    ObjectIsNumericValueOp, ObjectIsOp, OperationT_83b8, OperationT_8435, OperationT_AbortCSADcheckOp,
    OperationT_AllocateOp, OperationT_AnyConvertExternOp, OperationT_ArgumentsLengthOp, OperationT_ArrayAtomicRMWOp,
    OperationT_ArrayGetOp, OperationT_ArrayLengthOp, OperationT_ArraySetOp, OperationT_AssertNotNullOp,
    OperationT_AssumeMapOp, OperationT_AtomicRMWOp, OperationT_AtomicWord32PairOp, OperationT_BigIntBinopOp,
    OperationT_BigIntComparisonOp, OperationT_BigIntUnaryOp, OperationT_BitcastWord32PairToFloat64Op,
    OperationT_BranchOp, OperationT_CallOp, OperationT_CatchBlockBeginOp, OperationT_ChangeOp,
    OperationT_ChangeOrDeoptOp, OperationT_CheckEqualsInternalizedStringOp, OperationT_CheckExceptionOp,
    OperationT_CheckHomomorphicOp, OperationT_CheckMaglevTypeOp, OperationT_CheckMapsOp,
    OperationT_CheckTurboshaftTypeOfOp, OperationT_CheckedClosureOp, OperationT_CommentOp, OperationT_CompareMapsOp,
    OperationT_ComparisonOp, OperationT_ConvertJSPrimitiveToObjectOp, OperationT_ConvertJSPrimitiveToUntaggedOp,
    OperationT_ConvertOp, OperationT_ConvertUntaggedToJSPrimitiveOp, OperationT_ConvertWordToSmiOrDeoptOp,
    OperationT_DeadOp, OperationT_DebugBreakOp, OperationT_DebugPrintOp, OperationT_DeoptimizeIfOp,
    OperationT_DeoptimizeOp, OperationT_DidntThrowOp, OperationT_DoubleArrayMinMaxOp,
    OperationT_EnsureWritableFastElementsOp, OperationT_ExternConvertAnyOp, OperationT_FastApiCallOp,
    OperationT_FindOrderedHashEntryOp, OperationT_Float64SameValueOp, OperationT_FloatBinopOp, OperationT_FloatIsOp,
    OperationT_FloatUnaryOp, OperationT_FrameConstantOp, OperationT_FrameStateOp, OperationT_GenericBinopOp,
    OperationT_GenericUnopOp, OperationT_GlobalGetOp, OperationT_GlobalSetOp, OperationT_GotoOp, OperationT_IsNullOp,
    OperationT_IsRootConstantOp, OperationT_JSStackCheckOp, OperationT_LoadDataViewElementOp,
    OperationT_LoadDictionaryFieldOp, OperationT_LoadExternalPointerOp, OperationT_LoadFieldByIndexOp,
    OperationT_LoadMessageOp, OperationT_LoadOp, OperationT_LoadStackArgumentOp, OperationT_LoadStackPointerOp,
    OperationT_LoadTrustedPointerOp, OperationT_LoadTypedElementOp, OperationT_MajorGCForCompilerTestingOp,
    OperationT_MakeTupleOp, OperationT_MaybeGrowFastElementsOp, OperationT_MemoryBarrierOp, OperationT_MemoryCopyOp,
    OperationT_MemoryFillOp, OperationT_NewArgumentsElementsOp, OperationT_NewArrayOp, OperationT_NewConsStringOp,
    OperationT_NullOp, OperationT_ObjectIsNumericValueOp, OperationT_ObjectIsOp, OperationT_OsrValueOp,
    OperationT_OverflowCheckedBinopOp, OperationT_OverflowCheckedUnaryOp, OperationT_ParameterOp, OperationT_PauseOp,
    OperationT_PendingLoopPhiOp, OperationT_PhiOp, OperationT_PrepareForLoopOp, OperationT_ProcessWasmArgumentOp,
    OperationT_ProjectionOp, OperationT_RetainOp, OperationT_ReturnOp, OperationT_RootConstantOp,
    OperationT_RttCanonOp, OperationT_RuntimeAbortOp, OperationT_SameValueOp, OperationT_SelectOp,
    OperationT_SetStackPointerOp, OperationT_ShiftOp, OperationT_Simd128BinopOp, OperationT_Simd128ConstantOp,
    OperationT_Simd128ExtractLaneOp, OperationT_Simd128LaneMemoryOp, OperationT_Simd128LoadPairDeinterleaveOp,
    OperationT_Simd128LoadTransformOp, OperationT_Simd128MoveLaneOp, OperationT_Simd128ReduceOp,
    OperationT_Simd128ReplaceLaneOp, OperationT_Simd128ShiftOp, OperationT_Simd128ShuffleOp, OperationT_Simd128SplatOp,
    OperationT_Simd128TernaryOp, OperationT_Simd128TestOp, OperationT_Simd128UnaryOp, OperationT_Simd256BinopOp,
    OperationT_Simd256ConstantOp, OperationT_Simd256Extract128LaneOp, OperationT_Simd256LoadTransformOp,
    OperationT_Simd256ShiftOp, OperationT_Simd256ShufdOp, OperationT_Simd256ShufpsOp, OperationT_Simd256SplatOp,
    OperationT_Simd256TernaryOp, OperationT_Simd256UnaryOp, OperationT_Simd256UnpackOp, OperationT_SimdPack128To256Op,
    OperationT_StackPointerGreaterThanOp, OperationT_StackSlotOp, OperationT_StaticAssertOp,
    OperationT_StoreDataViewElementOp, OperationT_StoreMessageOp, OperationT_StoreOp, OperationT_StoreTypedElementOp,
    OperationT_StringAsWtf16Op, OperationT_StringAtOp, OperationT_StringComparisonOp, OperationT_StringConcatOp,
    OperationT_StringFromCodePointAtOp, OperationT_StringIndexOfOp, OperationT_StringLengthOp,
    OperationT_StringLocaleCompareIntlOp, OperationT_StringOrOddballStrictEqualOp,
    OperationT_StringPrepareForGetCodeUnitOp, OperationT_StringSliceOp, OperationT_StringSubstringOp,
    OperationT_StringToCaseIntlOp, OperationT_StructAtomicRMWOp, OperationT_StructGetOp, OperationT_StructSetOp,
    OperationT_SwitchOp, OperationT_TaggedBitcastOp, OperationT_TailCallOp, OperationT_ToNumberOrNumericOp,
    OperationT_TransitionAndStoreArrayElementOp, OperationT_TransitionElementsKindOp, OperationT_TrapIfOp,
    OperationT_TruncateJSPrimitiveToUntaggedOp, OperationT_TryChangeOp, OperationT_TypedArrayLengthOp,
    OperationT_UnreachableOp, OperationT_WasmAllocateArrayOp, OperationT_WasmAllocateStructOp,
    OperationT_WasmFXArgBufferOp, OperationT_WasmIncCoverageCounterOp, OperationT_WasmRefFuncOp,
    OperationT_WasmStackCheckOp, OperationT_WasmTrapOp, OperationT_WasmTypeAnnotationOp, OperationT_WasmTypeCastOp,
    OperationT_WasmTypeCheckOp, OperationT_WeakCollectionGetOp, OperationT_Word32PairBinopOp, OperationT_Word64Add3Op,
    OperationT_Word64AddSub128BinopOp, OperationT_Word64MulWideOp, OperationT_WordBinopDeoptOnOverflowOp,
    OperationT_WordBinopOp, OperationT_WordUnaryOp, OperationT_b460, OperationT_ce60, OperationT_f9dd, OsrValueOp,
    OverflowCheckedBinopOp, OverflowCheckedUnaryOp, ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp,
    ProcessWasmArgumentOp, ProjectionOp, RetainOp, ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp,
    SelectOp, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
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
use crate::src::copies::lib::__memory::allocator::allocator_OpIndex;
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::objects::contexts::Context;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssertTypesReducer_be4f {
    pub base: UniformReducerAdapter_fa3e,
    pub isolate_: *mut Isolate,
    // We cannot emit type assertions in graphs that have lowered fast api
    // calls that can throw, because a call to the type assertion builtin could
    // be emitted between the throwing call and the branch to the handler. This
    // will violate checks that we are not crossing runtime boundaries while an
    // exception is still pending.
    pub type_assertions_allowed_: bool,
}

impl AssertTypesReducer_be4f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter_fa3e::ctor(this as *mut UniformReducerAdapter_fa3e);
        (*this).isolate_ = PipelineData::isolate(Assembler_GraphVisitor_18f2::data(Self::Asm(this)));
        (*this).type_assertions_allowed_ =
            !PipelineData::graph_has_lowered_fast_api_calls(Assembler_GraphVisitor_18f2::data(Self::Asm(this)));
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UniformReducerAdapter_fa3e::dtor(this as *mut UniformReducerAdapter_fa3e); }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_GraphVisitor_18f2 {
        (this as *mut u8).sub(32) as *mut Assembler_GraphVisitor_18f2
    }

    #[inline]
    pub unsafe fn NoContextConstant(this: *mut Self) -> Tagged_Smi { Smi::FromInt(Context::kNoContext) }

    #[inline]
    pub unsafe fn ReduceInputGraphOperation_AbortCSADcheckOp_f2cc(
        this: *mut Self,
        ig_index: OpIndex,
        operation: *const AbortCSADcheckOp,
    ) -> OpIndex {
        let og_index = UniformReducerAdapter_fa3e_ReduceAbortCSADcheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceAbortCSADcheckContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AbortCSADcheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_AbortCSADcheckOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceAllocateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceAllocateContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AllocateOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_AllocateOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceAnyConvertExternContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceAnyConvertExternContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AnyConvertExternOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_AnyConvertExternOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceArgumentsLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceArgumentsLengthContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArgumentsLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ArgumentsLengthOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceArrayAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceArrayAtomicRMWContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArrayAtomicRMWOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ArrayAtomicRMWOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceArrayGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceArrayGetContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArrayGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ArrayGetOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceArrayLengthContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArrayLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ArrayLengthOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceArraySetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceArraySetContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ArraySetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ArraySetOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceAssertNotNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceAssertNotNullContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AssertNotNullOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_AssertNotNullOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceAssumeMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceAssumeMapContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AssumeMapOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_AssumeMapOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceAtomicRMWContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AtomicRMWOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_AtomicRMWOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceAtomicWord32PairContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceAtomicWord32PairContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_AtomicWord32PairOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_AtomicWord32PairOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceBigIntBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceBigIntBinopContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BigIntBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_BigIntBinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceBigIntComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceBigIntComparisonContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BigIntComparisonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_BigIntComparisonOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceBigIntUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceBigIntUnaryContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BigIntUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_BigIntUnaryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceBitcastWord32PairToFloat64Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceBitcastWord32PairToFloat64Continuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_BitcastWord32PairToFloat64Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_BitcastWord32PairToFloat64Op::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceBranchContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceBranchContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_BranchOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCallContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_CallOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCatchBlockBeginContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCatchBlockBeginContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CatchBlockBeginOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CatchBlockBeginOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceChangeContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_ChangeOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceChangeOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceChangeOrDeoptContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ChangeOrDeoptOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ChangeOrDeoptOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckEqualsInternalizedStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCheckEqualsInternalizedStringContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckEqualsInternalizedStringOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CheckEqualsInternalizedStringOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckExceptionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCheckExceptionContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckExceptionOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CheckExceptionOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckHomomorphicContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCheckHomomorphicContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckHomomorphicOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CheckHomomorphicOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckMaglevTypeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCheckMaglevTypeContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckMaglevTypeOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CheckMaglevTypeOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCheckMapsContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckMapsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CheckMapsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckTurboshaftTypeOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCheckTurboshaftTypeOfContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckTurboshaftTypeOfOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CheckTurboshaftTypeOfOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCheckedClosureContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCheckedClosureContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CheckedClosureOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CheckedClosureOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCommentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCommentContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CommentOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CommentOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceCompareMapsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceCompareMapsContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_CompareMapsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_CompareMapsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceComparisonContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ComparisonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ComparisonOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceConstantContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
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
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToObjectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToObjectContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertJSPrimitiveToObjectOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ConvertJSPrimitiveToObjectOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertJSPrimitiveToUntaggedOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ConvertJSPrimitiveToUntaggedOp::IsBlockTerminator() {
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
        let og_index =
            UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::ReduceInputGraph(
                &mut UniformReducerAdapter_fa3e_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
                    this as *mut EmitProjectionReducer_a3af,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_f8c1(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_83b8::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceConvertContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ConvertOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertUntaggedToJSPrimitiveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertUntaggedToJSPrimitiveOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ConvertUntaggedToJSPrimitiveOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceConvertWordToSmiOrDeoptContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceConvertWordToSmiOrDeoptContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ConvertWordToSmiOrDeoptOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ConvertWordToSmiOrDeoptOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceDeadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceDeadContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_DeadOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceDebugBreakContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceDebugBreakContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DebugBreakOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_DebugBreakOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceDebugPrintContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceDebugPrintContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DebugPrintOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_DebugPrintOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceDeoptimizeIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceDeoptimizeIfContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DeoptimizeIfOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_DeoptimizeIfOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceDeoptimizeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceDeoptimizeContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DeoptimizeOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_DeoptimizeOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceDidntThrowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceDidntThrowContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DidntThrowOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_DidntThrowOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceDoubleArrayMinMaxContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceDoubleArrayMinMaxContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_DoubleArrayMinMaxOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_DoubleArrayMinMaxOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceEnsureWritableFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceEnsureWritableFastElementsContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_EnsureWritableFastElementsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_EnsureWritableFastElementsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceExternConvertAnyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceExternConvertAnyContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ExternConvertAnyOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ExternConvertAnyOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFastApiCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFastApiCallContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FastApiCallOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_FastApiCallOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFindOrderedHashEntryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFindOrderedHashEntryContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FindOrderedHashEntryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_FindOrderedHashEntryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFloat64SameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFloat64SameValueContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Float64SameValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Float64SameValueOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFloatBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFloatBinopContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FloatBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_FloatBinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFloatIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFloatIsContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FloatIsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_FloatIsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFloatUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFloatUnaryContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FloatUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_FloatUnaryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFrameConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFrameConstantContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FrameConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_FrameConstantOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceFrameStateContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceFrameStateContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_FrameStateOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_FrameStateOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceGenericBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceGenericBinopContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GenericBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_GenericBinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceGenericUnopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceGenericUnopContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GenericUnopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_GenericUnopOp::IsBlockTerminator() {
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
        let og_index =
            UniformReducerAdapter_fa3e_ReduceGetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
                &mut UniformReducerAdapter_fa3e_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
                    this as *mut EmitProjectionReducer_a3af,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_c244(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_b460::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceGlobalGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceGlobalGetContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GlobalGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_GlobalGetOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceGlobalSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceGlobalSetContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_GlobalSetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_GlobalSetOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceGotoContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceGotoContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_GotoOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceIsNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceIsNullContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_IsNullOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceIsRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceIsRootConstantContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_IsRootConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_IsRootConstantOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceJSStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceJSStackCheckContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_JSStackCheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_JSStackCheckOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadDataViewElementContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadDataViewElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadDataViewElementOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadDictionaryFieldContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadDictionaryFieldContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadDictionaryFieldOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadDictionaryFieldOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadExternalPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadExternalPointerContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadExternalPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadExternalPointerOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadFieldByIndexContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadFieldByIndexContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadFieldByIndexOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadFieldByIndexOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadMessageContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadMessageOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadMessageOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_LoadOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadRootRegisterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadRootRegisterContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadStackArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadStackArgumentContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadStackArgumentOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadStackArgumentOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadStackPointerContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadStackPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadStackPointerOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadTrustedPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadTrustedPointerContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadTrustedPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadTrustedPointerOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceLoadTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceLoadTypedElementContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_LoadTypedElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_LoadTypedElementOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceMajorGCForCompilerTestingContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceMajorGCForCompilerTestingContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MajorGCForCompilerTestingOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_MajorGCForCompilerTestingOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceMakeTupleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceMakeTupleContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MakeTupleOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_MakeTupleOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceMaybeGrowFastElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceMaybeGrowFastElementsContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MaybeGrowFastElementsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_MaybeGrowFastElementsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceMemoryBarrierContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceMemoryBarrierContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MemoryBarrierOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_MemoryBarrierOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceMemoryCopyContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceMemoryCopyContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MemoryCopyOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_MemoryCopyOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceMemoryFillContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceMemoryFillContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_MemoryFillOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_MemoryFillOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceNewArgumentsElementsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceNewArgumentsElementsContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_NewArgumentsElementsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_NewArgumentsElementsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceNewArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceNewArrayContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_NewArrayOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_NewArrayOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceNewConsStringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceNewConsStringContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_NewConsStringOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_NewConsStringOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceNullContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceNullContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_NullOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceObjectIsNumericValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceObjectIsNumericValueContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ObjectIsNumericValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ObjectIsNumericValueOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceObjectIsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceObjectIsContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ObjectIsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ObjectIsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceOsrValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceOsrValueContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_OsrValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_OsrValueOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceOverflowCheckedBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceOverflowCheckedBinopContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_OverflowCheckedBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_OverflowCheckedBinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceOverflowCheckedUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceOverflowCheckedUnaryContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_OverflowCheckedUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_OverflowCheckedUnaryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceParameterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceParameterContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ParameterOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ParameterOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReducePauseContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReducePauseContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_PauseOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReducePendingLoopPhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReducePendingLoopPhiContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_PendingLoopPhiOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_PendingLoopPhiOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReducePhiContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReducePhiContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_PhiOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReducePrepareForLoopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReducePrepareForLoopContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_PrepareForLoopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_PrepareForLoopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceProcessWasmArgumentContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceProcessWasmArgumentContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ProcessWasmArgumentOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ProcessWasmArgumentOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceProjectionContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceProjectionContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ProjectionOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ProjectionOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceRetainContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceRetainContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_RetainOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceReturnContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceReturnContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_ReturnOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceRootConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceRootConstantContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_RootConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_RootConstantOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceRttCanonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceRttCanonContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_RttCanonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_RttCanonOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceRuntimeAbortContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceRuntimeAbortContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_RuntimeAbortOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_RuntimeAbortOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSameValueContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSameValueContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SameValueOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_SameValueOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSelectContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSelectContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_SelectOp::IsBlockTerminator() {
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
        let og_index =
            UniformReducerAdapter_fa3e_ReduceSetContinuationPreservedEmbedderDataContinuation::ReduceInputGraph(
                &mut UniformReducerAdapter_fa3e_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
                    this as *mut EmitProjectionReducer_a3af,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_59df(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ce60::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSetStackPointerContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSetStackPointerContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SetStackPointerOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_SetStackPointerOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceShiftContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_ShiftOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128BinopContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128BinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128BinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128ConstantContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128ConstantOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ExtractLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128ExtractLaneContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ExtractLaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128ExtractLaneOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128LaneMemoryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128LaneMemoryContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128LaneMemoryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128LaneMemoryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128LoadPairDeinterleaveContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128LoadPairDeinterleaveContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128LoadPairDeinterleaveOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128LoadPairDeinterleaveOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128LoadTransformContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128LoadTransformOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128LoadTransformOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128MoveLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128MoveLaneContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128MoveLaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128MoveLaneOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ReduceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128ReduceContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ReduceOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128ReduceOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ReplaceLaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128ReplaceLaneContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ReplaceLaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128ReplaceLaneOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128ShiftContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ShiftOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128ShiftOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128ShuffleContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128ShuffleContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128ShuffleOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128ShuffleOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128SplatContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128SplatOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128SplatOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128TernaryContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128TernaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128TernaryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128TestContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128TestContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128TestOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128TestOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd128UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd128UnaryContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd128UnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd128UnaryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256BinopContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256BinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256BinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ConstantContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256ConstantContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ConstantOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256ConstantOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256Extract128LaneContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256Extract128LaneContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256Extract128LaneOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256Extract128LaneOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256LoadTransformContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256LoadTransformContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256LoadTransformOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256LoadTransformOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ShiftContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256ShiftContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ShiftOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256ShiftOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ShufdContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256ShufdContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ShufdOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256ShufdOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256ShufpsContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256ShufpsContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256ShufpsOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256ShufpsOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256SplatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256SplatContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256SplatOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256SplatOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256TernaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256TernaryContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256TernaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256TernaryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256UnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256UnaryContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256UnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256UnaryOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimd256UnpackContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimd256UnpackContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Simd256UnpackOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Simd256UnpackOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSimdPack128To256Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSimdPack128To256Continuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_SimdPack128To256Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_SimdPack128To256Op::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStackPointerGreaterThanContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStackPointerGreaterThanContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StackPointerGreaterThanOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StackPointerGreaterThanOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStackSlotContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStackSlotContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StackSlotOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StackSlotOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStaticAssertContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStaticAssertContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StaticAssertOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StaticAssertOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStoreDataViewElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStoreDataViewElementContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StoreDataViewElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StoreDataViewElementOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStoreMessageContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStoreMessageContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StoreMessageOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StoreMessageOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStoreContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStoreContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_StoreOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStoreTypedElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStoreTypedElementContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StoreTypedElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StoreTypedElementOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringAsWtf16Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringAsWtf16Continuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringAsWtf16Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringAsWtf16Op::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringAtContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringAtOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringAtOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringComparisonContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringComparisonContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringComparisonOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringComparisonOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringConcatContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringConcatContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringConcatOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringConcatOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringFromCodePointAtContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringFromCodePointAtContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringFromCodePointAtOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringFromCodePointAtOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringIndexOfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringIndexOfContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringIndexOfOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringIndexOfOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringLengthContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringLengthOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringLocaleCompareIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringLocaleCompareIntlContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringLocaleCompareIntlOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringLocaleCompareIntlOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringOrOddballStrictEqualContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringOrOddballStrictEqualContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringOrOddballStrictEqualOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringOrOddballStrictEqualOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringPrepareForGetCodeUnitContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringPrepareForGetCodeUnitContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringPrepareForGetCodeUnitOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringPrepareForGetCodeUnitOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringSliceContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringSliceContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringSliceOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringSliceOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringSubstringContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringSubstringContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringSubstringOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringSubstringOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStringToCaseIntlContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStringToCaseIntlContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StringToCaseIntlOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StringToCaseIntlOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStructAtomicRMWContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStructAtomicRMWContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StructAtomicRMWOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StructAtomicRMWOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStructGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStructGetContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StructGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StructGetOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceStructSetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceStructSetContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_StructSetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_StructSetOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceSwitchContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceSwitchContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_SwitchOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTaggedBitcastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTaggedBitcastContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TaggedBitcastOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_TaggedBitcastOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTailCallContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTailCallContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TailCallOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_TailCallOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceToNumberOrNumericContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceToNumberOrNumericContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_ToNumberOrNumericOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_ToNumberOrNumericOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTransitionAndStoreArrayElementContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTransitionAndStoreArrayElementContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TransitionAndStoreArrayElementOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_TransitionAndStoreArrayElementOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTransitionElementsKindContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTransitionElementsKindContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TransitionElementsKindOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_TransitionElementsKindOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTransitionElementsKindOrCheckMapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTransitionElementsKindOrCheckMapContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_5393(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_f9dd::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTrapIfContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTrapIfContinuation::new(this as *mut EmitProjectionReducer_a3af),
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
        if OperationT_TrapIfOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToUntaggedContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TruncateJSPrimitiveToUntaggedOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_TruncateJSPrimitiveToUntaggedOp::IsBlockTerminator() {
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
        let og_index =
            UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::ReduceInputGraph(
                &mut UniformReducerAdapter_fa3e_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
                    this as *mut EmitProjectionReducer_a3af,
                ),
                ig_index,
                operation,
            );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_f07a(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_8435::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTryChangeContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTryChangeContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TryChangeOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_TryChangeOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceTypedArrayLengthContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceTypedArrayLengthContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_TypedArrayLengthOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_TypedArrayLengthOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceUnreachableContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceUnreachableContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_UnreachableOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_UnreachableOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmAllocateArrayContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmAllocateArrayContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmAllocateArrayOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmAllocateArrayOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmAllocateStructContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmAllocateStructContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmAllocateStructOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmAllocateStructOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmFXArgBufferContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmFXArgBufferContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmFXArgBufferOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmFXArgBufferOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmIncCoverageCounterContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmIncCoverageCounterContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmIncCoverageCounterOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmIncCoverageCounterOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmRefFuncContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmRefFuncContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmRefFuncOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmRefFuncOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmStackCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmStackCheckContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmStackCheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmStackCheckOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTrapContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmTrapContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTrapOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmTrapOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTypeAnnotationContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmTypeAnnotationContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTypeAnnotationOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmTypeAnnotationOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTypeCastContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmTypeCastContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTypeCastOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmTypeCastOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWasmTypeCheckContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWasmTypeCheckContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WasmTypeCheckOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WasmTypeCheckOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWeakCollectionGetContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWeakCollectionGetContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WeakCollectionGetOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WeakCollectionGetOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWord32PairBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWord32PairBinopContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word32PairBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Word32PairBinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWord64Add3Continuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWord64Add3Continuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word64Add3Op(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Word64Add3Op::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWord64AddSub128BinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWord64AddSub128BinopContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word64AddSub128BinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Word64AddSub128BinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWord64MulWideContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWord64MulWideContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_Word64MulWideOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_Word64MulWideOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWordBinopDeoptOnOverflowContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWordBinopDeoptOnOverflowContinuation::new(
                this as *mut EmitProjectionReducer_a3af,
            ),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WordBinopDeoptOnOverflowOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WordBinopDeoptOnOverflowOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWordBinopContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWordBinopContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WordBinopOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WordBinopOp::IsBlockTerminator() {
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
        let og_index = UniformReducerAdapter_fa3e_ReduceWordUnaryContinuation::ReduceInputGraph(
            &mut UniformReducerAdapter_fa3e_ReduceWordUnaryContinuation::new(this as *mut EmitProjectionReducer_a3af),
            ig_index,
            operation,
        );
        if !og_index.valid() {
            return og_index;
        }
        if !CanBeTyped_WordUnaryOp(operation) {
            return og_index;
        }
        // Unfortunately, we cannot insert assertions after block terminators, so we
        // skip them here.
        if OperationT_WordUnaryOp::IsBlockTerminator() {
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
            AssemblerOpInterface_2be5::Unreachable(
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
                rt::large!(actual_value_indices, SmallVector_OpIndex_6);
                SmallVector_OpIndex_6::ctor_initializer_list_OpIndex(
                    actual_value_indices,
                    initializer_list_OpIndex {
                        __begin_: &[value] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    },
                    rt::zeroed!(allocator_OpIndex),
                );
                let _actual_value_indices = rt::guard(actual_value_indices);
                {
                    rt::large_temp!(t_1, SmallVector_OpIndex_6);
                    SmallVector_OpIndex_6::ctor(t_1.p(), actual_value_indices);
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
                let value_high = AssemblerOpInterface_2be5::TruncateWord64ToWord32(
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
                    ConstOrV_Word64_usize::new_Word64(AssemblerOpInterface_2be5::Word64ShiftRightLogical(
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
                        ConstOrV_Word64_usize::new_OpIndex(value),
                        ConstOrV_Word32_u32::new(32),
                    )),
                )
                .base;
                let value_low = AssemblerOpInterface_2be5::TruncateWord64ToWord32(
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
                    ConstOrV_Word64_usize::new_OpIndex(value),
                )
                .base;
                rt::large!(actual_value_indices, SmallVector_OpIndex_6);
                SmallVector_OpIndex_6::ctor_initializer_list_OpIndex(
                    actual_value_indices,
                    initializer_list_OpIndex {
                        __begin_: &[value_high, value_low] as *const [OpIndex; 2] as *const OpIndex,
                        __size_: 2,
                    },
                    rt::zeroed!(allocator_OpIndex),
                );
                let _actual_value_indices_2 = rt::guard(actual_value_indices);
                {
                    rt::large_temp!(t_2, SmallVector_OpIndex_6);
                    SmallVector_OpIndex_6::ctor(t_2.p(), actual_value_indices);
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
                rt::large!(actual_value_indices, SmallVector_OpIndex_6);
                SmallVector_OpIndex_6::ctor_initializer_list_OpIndex(
                    actual_value_indices,
                    initializer_list_OpIndex {
                        __begin_: &[value] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    },
                    rt::zeroed!(allocator_OpIndex),
                );
                let _actual_value_indices_3 = rt::guard(actual_value_indices);
                {
                    rt::large_temp!(t_3, SmallVector_OpIndex_6);
                    SmallVector_OpIndex_6::ctor(t_3.p(), actual_value_indices);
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
                rt::large!(actual_value_indices, SmallVector_OpIndex_6);
                SmallVector_OpIndex_6::ctor_initializer_list_OpIndex(
                    actual_value_indices,
                    initializer_list_OpIndex {
                        __begin_: &[value] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    },
                    rt::zeroed!(allocator_OpIndex),
                );
                let _actual_value_indices_4 = rt::guard(actual_value_indices);
                {
                    rt::large_temp!(t_4, SmallVector_OpIndex_6);
                    SmallVector_OpIndex_6::ctor(t_4.p(), actual_value_indices);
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
        actual_value_indices: *mut SmallVector_OpIndex_6,
        type_: *const Type,
    ) {
        let op_id = Smi::FromInt(original_value.id() as i32);
        // Add expected type and operation id.
        let expected_type = Type::AllocateOnHeap(type_, AssertTypesReducer_be4f::factory((*this).this_));
        SmallVector_OpIndex_6::push_back(
            actual_value_indices,
            AssemblerOpInterface_2be5::HeapConstant_TurboshaftType(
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
        SmallVector_OpIndex_6::push_back(
            actual_value_indices,
            AssemblerOpInterface_2be5::SmiConstant(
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
        SmallVector_OpIndex_6::push_back(
            actual_value_indices,
            AssemblerOpInterface_2be5::SmiConstant(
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
        AssemblerOpInterface_2be5::CallBuiltin(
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
            V_LazyFrameState::new_OpIndex(OpIndex::Invalid()),
            Vector_OpIndex::new_OpIndex_ptr(
                SmallVector_OpIndex_6::data(actual_value_indices),
                SmallVector_OpIndex_6::size(actual_value_indices),
            ),
            CanThrow::new(false),
            (*(*this).this_).isolate_,
        );
    }
}

impl AssertTypesReducer_be4f {
    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }
}
