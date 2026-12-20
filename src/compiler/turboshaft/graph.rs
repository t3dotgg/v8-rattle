// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/graph.cc, src/compiler/turboshaft/graph.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__utility::swap::{swap_u32, swap_usize};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::src::base::logging::{CmpLTImpl_usize_usize, V8_Fatal};
use crate::src::base::small_vector::SmallVector_Block_ptr_8;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{
    VectorOf_OpIndex, Vector_Block_ptr, Vector_Case, Vector_EffectHandler, Vector_OpIndex, Vector_const_OpIndex,
    Vector_const_RegisterRepresentation, Vector_u32,
};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::index::{
    BlockIndex, OpIndex, OptionalOpIndex, OptionalV_Any, OptionalV_EagerFrameState, OptionalV_LazyFrameState,
    OptionalV_Map, OptionalV_String_, OptionalV_Word32, OptionalV_Word64, ShadowyOpIndex, ShadowyOpIndexVectorWrapper,
    kSlotsPerId,
};
use crate::src::compiler::turboshaft::loop_unrolling_reducer::LoopUnrollingAnalyzer;
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, AnyConvertExternOp, ArgumentsLengthOp, ArgumentsLengthOp_Kind, ArrayAtomicRMWOp,
    ArrayGetOp, ArrayLengthOp, ArraySetOp, ArraySetOp_Kind, AssertNotNullOp, AssumeMapOp, AtomicRMWOp,
    AtomicRMWOp_BinOp, AtomicWord32PairOp, AtomicWord32PairOp_Kind, BigIntBinopOp, BigIntBinopOp_Kind,
    BigIntComparisonOp, BigIntComparisonOp_Kind, BigIntUnaryOp, BigIntUnaryOp_Kind, BitcastWord32PairToFloat64Op,
    BranchOp, CallOp, CatchBlockBeginOp, ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp,
    ChangeOrDeoptOp_Kind, CheckEqualsInternalizedStringOp, CheckExceptionOp, CheckHomomorphicOp, CheckMaglevTypeOp,
    CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp, CommentOp, CompareMapsOp, ComparisonOp, ComparisonOp_Kind,
    ConstantOp, ConstantOp_Kind, ConstantOp_Storage, ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp,
    ConvertJSPrimitiveToUntaggedOp_InputAssumptions, ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp, ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind, ConvertOp, ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp,
    ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp, ConvertWordToSmiOrDeoptOp_InputInterpretation, DeadOp, DebugBreakOp, DebugPrintOp,
    DeoptimizeIfOp, DeoptimizeOp, DidntThrowOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOp_Kind,
    EnsureWritableFastElementsOp, ExternConvertAnyOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp,
    FindOrderedHashEntryOp_Kind, FixedArityOperationT_0_ArgumentsLengthOp, FixedArityOperationT_0_CatchBlockBeginOp,
    FixedArityOperationT_0_CommentOp, FixedArityOperationT_0_ConstantOp, FixedArityOperationT_0_DeadOp,
    FixedArityOperationT_0_DebugBreakOp, FixedArityOperationT_0_FrameConstantOp, FixedArityOperationT_0_GotoOp,
    FixedArityOperationT_0_LoadRootRegisterOp, FixedArityOperationT_0_LoadStackPointerOp,
    FixedArityOperationT_0_MajorGCForCompilerTestingOp, FixedArityOperationT_0_MemoryBarrierOp,
    FixedArityOperationT_0_NullOp, FixedArityOperationT_0_OsrValueOp, FixedArityOperationT_0_ParameterOp,
    FixedArityOperationT_0_PauseOp, FixedArityOperationT_0_RootConstantOp, FixedArityOperationT_0_RuntimeAbortOp,
    FixedArityOperationT_0_Simd128ConstantOp, FixedArityOperationT_0_Simd256ConstantOp,
    FixedArityOperationT_0_StackSlotOp, FixedArityOperationT_0_UnreachableOp, FixedArityOperationT_0_WasmFXArgBufferOp,
    FixedArityOperationT_0_WasmIncCoverageCounterOp, FixedArityOperationT_0_WasmStackCheckOp,
    FixedArityOperationT_0_d8d6, FixedArityOperationT_1_3461, FixedArityOperationT_1_AbortCSADcheckOp,
    FixedArityOperationT_1_AllocateOp, FixedArityOperationT_1_AnyConvertExternOp, FixedArityOperationT_1_AssumeMapOp,
    FixedArityOperationT_1_BigIntUnaryOp, FixedArityOperationT_1_BranchOp, FixedArityOperationT_1_ChangeOp,
    FixedArityOperationT_1_CheckExceptionOp, FixedArityOperationT_1_CheckMaglevTypeOp,
    FixedArityOperationT_1_CheckTurboshaftTypeOfOp, FixedArityOperationT_1_ConvertJSPrimitiveToUntaggedOp,
    FixedArityOperationT_1_ConvertOp, FixedArityOperationT_1_ConvertUntaggedToJSPrimitiveOp,
    FixedArityOperationT_1_DeoptimizeOp, FixedArityOperationT_1_DidntThrowOp,
    FixedArityOperationT_1_DoubleArrayMinMaxOp, FixedArityOperationT_1_ExternConvertAnyOp,
    FixedArityOperationT_1_FloatIsOp, FixedArityOperationT_1_FloatUnaryOp, FixedArityOperationT_1_GlobalGetOp,
    FixedArityOperationT_1_IsNullOp, FixedArityOperationT_1_IsRootConstantOp,
    FixedArityOperationT_1_LoadExternalPointerOp, FixedArityOperationT_1_LoadMessageOp,
    FixedArityOperationT_1_NewArgumentsElementsOp, FixedArityOperationT_1_NewArrayOp,
    FixedArityOperationT_1_ObjectIsNumericValueOp, FixedArityOperationT_1_ObjectIsOp,
    FixedArityOperationT_1_OverflowCheckedUnaryOp, FixedArityOperationT_1_PendingLoopPhiOp,
    FixedArityOperationT_1_PrepareForLoopOp, FixedArityOperationT_1_ProjectionOp, FixedArityOperationT_1_RetainOp,
    FixedArityOperationT_1_RttCanonOp, FixedArityOperationT_1_SetStackPointerOp,
    FixedArityOperationT_1_Simd128ExtractLaneOp, FixedArityOperationT_1_Simd128ReduceOp,
    FixedArityOperationT_1_Simd128SplatOp, FixedArityOperationT_1_Simd128TestOp, FixedArityOperationT_1_Simd128UnaryOp,
    FixedArityOperationT_1_Simd256Extract128LaneOp, FixedArityOperationT_1_Simd256ShufdOp,
    FixedArityOperationT_1_Simd256SplatOp, FixedArityOperationT_1_Simd256UnaryOp,
    FixedArityOperationT_1_StackPointerGreaterThanOp, FixedArityOperationT_1_StaticAssertOp,
    FixedArityOperationT_1_StringAsWtf16Op, FixedArityOperationT_1_StringLengthOp,
    FixedArityOperationT_1_StringPrepareForGetCodeUnitOp, FixedArityOperationT_1_SwitchOp,
    FixedArityOperationT_1_TaggedBitcastOp, FixedArityOperationT_1_TransitionElementsKindOp,
    FixedArityOperationT_1_TryChangeOp, FixedArityOperationT_1_TypedArrayLengthOp,
    FixedArityOperationT_1_WasmAllocateStructOp, FixedArityOperationT_1_WasmRefFuncOp,
    FixedArityOperationT_1_WasmTypeAnnotationOp, FixedArityOperationT_1_WordUnaryOp, FixedArityOperationT_1_a297,
    FixedArityOperationT_2_951e, FixedArityOperationT_2_ArrayGetOp, FixedArityOperationT_2_BigIntComparisonOp,
    FixedArityOperationT_2_BitcastWord32PairToFloat64Op, FixedArityOperationT_2_ChangeOrDeoptOp,
    FixedArityOperationT_2_CheckHomomorphicOp, FixedArityOperationT_2_CheckedClosureOp,
    FixedArityOperationT_2_ComparisonOp, FixedArityOperationT_2_ConvertWordToSmiOrDeoptOp,
    FixedArityOperationT_2_DeoptimizeIfOp, FixedArityOperationT_2_EnsureWritableFastElementsOp,
    FixedArityOperationT_2_FindOrderedHashEntryOp, FixedArityOperationT_2_Float64SameValueOp,
    FixedArityOperationT_2_FloatBinopOp, FixedArityOperationT_2_GlobalSetOp, FixedArityOperationT_2_LoadFieldByIndexOp,
    FixedArityOperationT_2_LoadStackArgumentOp, FixedArityOperationT_2_LoadTrustedPointerOp,
    FixedArityOperationT_2_OverflowCheckedBinopOp, FixedArityOperationT_2_ProcessWasmArgumentOp,
    FixedArityOperationT_2_SameValueOp, FixedArityOperationT_2_ShiftOp, FixedArityOperationT_2_Simd128BinopOp,
    FixedArityOperationT_2_Simd128LoadPairDeinterleaveOp, FixedArityOperationT_2_Simd128LoadTransformOp,
    FixedArityOperationT_2_Simd128MoveLaneOp, FixedArityOperationT_2_Simd128ReplaceLaneOp,
    FixedArityOperationT_2_Simd128ShiftOp, FixedArityOperationT_2_Simd128ShuffleOp,
    FixedArityOperationT_2_Simd256BinopOp, FixedArityOperationT_2_Simd256LoadTransformOp,
    FixedArityOperationT_2_Simd256ShiftOp, FixedArityOperationT_2_Simd256ShufpsOp,
    FixedArityOperationT_2_Simd256UnpackOp, FixedArityOperationT_2_SimdPack128To256Op,
    FixedArityOperationT_2_StoreMessageOp, FixedArityOperationT_2_StringAtOp,
    FixedArityOperationT_2_StringComparisonOp, FixedArityOperationT_2_StringFromCodePointAtOp,
    FixedArityOperationT_2_StringOrOddballStrictEqualOp, FixedArityOperationT_2_WasmAllocateArrayOp,
    FixedArityOperationT_2_WeakCollectionGetOp, FixedArityOperationT_2_Word64MulWideOp,
    FixedArityOperationT_2_WordBinopOp, FixedArityOperationT_2_c8bc, FixedArityOperationT_3_487d,
    FixedArityOperationT_3_62d3, FixedArityOperationT_3_ArraySetOp, FixedArityOperationT_3_BigIntBinopOp,
    FixedArityOperationT_3_ConvertJSPrimitiveToObjectOp, FixedArityOperationT_3_GenericUnopOp,
    FixedArityOperationT_3_MemoryCopyOp, FixedArityOperationT_3_MemoryFillOp, FixedArityOperationT_3_NewConsStringOp,
    FixedArityOperationT_3_SelectOp, FixedArityOperationT_3_Simd128LaneMemoryOp,
    FixedArityOperationT_3_Simd128TernaryOp, FixedArityOperationT_3_Simd256TernaryOp,
    FixedArityOperationT_3_StringConcatOp, FixedArityOperationT_3_StringIndexOfOp,
    FixedArityOperationT_3_StringSliceOp, FixedArityOperationT_3_StringSubstringOp,
    FixedArityOperationT_3_StringToCaseIntlOp, FixedArityOperationT_3_ToNumberOrNumericOp,
    FixedArityOperationT_3_Word64Add3Op, FixedArityOperationT_3_WordBinopDeoptOnOverflowOp,
    FixedArityOperationT_3_e1e1, FixedArityOperationT_4_GenericBinopOp, FixedArityOperationT_4_LoadDataViewElementOp,
    FixedArityOperationT_4_LoadDictionaryFieldOp, FixedArityOperationT_4_LoadTypedElementOp,
    FixedArityOperationT_4_Word32PairBinopOp, FixedArityOperationT_4_Word64AddSub128BinopOp,
    FixedArityOperationT_5_MaybeGrowFastElementsOp, FixedArityOperationT_5_StoreDataViewElementOp,
    FixedArityOperationT_5_StoreTypedElementOp, FixedArityOperationT_6_StringLocaleCompareIntlOp, Float64SameValueOp,
    FloatBinopOp, FloatBinopOp_Kind, FloatIsOp, FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp, FrameConstantOp_Kind,
    FrameStateOp, GenericBinopOp, GenericBinopOp_Kind, GenericUnopOp, GenericUnopOp_Kind,
    GetContinuationPreservedEmbedderDataOp, GlobalGetOp, GlobalSetOp, GotoOp, IsNullOp, IsRootConstantOp,
    JSStackCheckOp, JSStackCheckOp_Kind, LoadDataViewElementOp, LoadDictionaryFieldOp, LoadExternalPointerOp,
    LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOp_Kind, LoadRootRegisterOp, LoadStackArgumentOp,
    LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp, MajorGCForCompilerTestingOp, MakeTupleOp,
    MaybeGrowFastElementsOp, MemoryBarrierOp, MemoryCopyOp, MemoryFillOp, NewArgumentsElementsOp, NewArrayOp,
    NewArrayOp_Kind, NewConsStringOp, NullOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOp_InputAssumptions, ObjectIsOp_Kind, OpEffects, Operation, OperationT_83b8, OperationT_8435,
    OperationT_AbortCSADcheckOp, OperationT_AllocateOp, OperationT_AnyConvertExternOp, OperationT_ArgumentsLengthOp,
    OperationT_ArrayAtomicRMWOp, OperationT_ArrayGetOp, OperationT_ArrayLengthOp, OperationT_ArraySetOp,
    OperationT_AssertNotNullOp, OperationT_AssumeMapOp, OperationT_AtomicRMWOp, OperationT_AtomicWord32PairOp,
    OperationT_BigIntBinopOp, OperationT_BigIntComparisonOp, OperationT_BigIntUnaryOp,
    OperationT_BitcastWord32PairToFloat64Op, OperationT_BranchOp, OperationT_CallOp, OperationT_CatchBlockBeginOp,
    OperationT_ChangeOp, OperationT_ChangeOrDeoptOp, OperationT_CheckEqualsInternalizedStringOp,
    OperationT_CheckExceptionOp, OperationT_CheckHomomorphicOp, OperationT_CheckMaglevTypeOp, OperationT_CheckMapsOp,
    OperationT_CheckTurboshaftTypeOfOp, OperationT_CheckedClosureOp, OperationT_CommentOp, OperationT_CompareMapsOp,
    OperationT_ComparisonOp, OperationT_ConstantOp, OperationT_ConvertJSPrimitiveToObjectOp,
    OperationT_ConvertJSPrimitiveToUntaggedOp, OperationT_ConvertOp, OperationT_ConvertUntaggedToJSPrimitiveOp,
    OperationT_ConvertWordToSmiOrDeoptOp, OperationT_DeadOp, OperationT_DebugBreakOp, OperationT_DebugPrintOp,
    OperationT_DeoptimizeIfOp, OperationT_DeoptimizeOp, OperationT_DidntThrowOp, OperationT_DoubleArrayMinMaxOp,
    OperationT_EnsureWritableFastElementsOp, OperationT_ExternConvertAnyOp, OperationT_FastApiCallOp,
    OperationT_FindOrderedHashEntryOp, OperationT_Float64SameValueOp, OperationT_FloatBinopOp, OperationT_FloatIsOp,
    OperationT_FloatUnaryOp, OperationT_FrameConstantOp, OperationT_FrameStateOp, OperationT_GenericBinopOp,
    OperationT_GenericUnopOp, OperationT_GlobalGetOp, OperationT_GlobalSetOp, OperationT_GotoOp, OperationT_IsNullOp,
    OperationT_IsRootConstantOp, OperationT_JSStackCheckOp, OperationT_LoadDataViewElementOp,
    OperationT_LoadDictionaryFieldOp, OperationT_LoadExternalPointerOp, OperationT_LoadFieldByIndexOp,
    OperationT_LoadMessageOp, OperationT_LoadOp, OperationT_LoadRootRegisterOp, OperationT_LoadStackArgumentOp,
    OperationT_LoadStackPointerOp, OperationT_LoadTrustedPointerOp, OperationT_LoadTypedElementOp,
    OperationT_MajorGCForCompilerTestingOp, OperationT_MakeTupleOp, OperationT_MaybeGrowFastElementsOp,
    OperationT_MemoryBarrierOp, OperationT_MemoryCopyOp, OperationT_MemoryFillOp, OperationT_NewArgumentsElementsOp,
    OperationT_NewArrayOp, OperationT_NewConsStringOp, OperationT_NullOp, OperationT_ObjectIsNumericValueOp,
    OperationT_ObjectIsOp, OperationT_OsrValueOp, OperationT_OverflowCheckedBinopOp, OperationT_OverflowCheckedUnaryOp,
    OperationT_ParameterOp, OperationT_PauseOp, OperationT_PendingLoopPhiOp, OperationT_PhiOp,
    OperationT_PrepareForLoopOp, OperationT_ProcessWasmArgumentOp, OperationT_ProjectionOp, OperationT_RetainOp,
    OperationT_ReturnOp, OperationT_RootConstantOp, OperationT_RttCanonOp, OperationT_RuntimeAbortOp,
    OperationT_SameValueOp, OperationT_SelectOp, OperationT_SetStackPointerOp, OperationT_ShiftOp,
    OperationT_Simd128BinopOp, OperationT_Simd128ConstantOp, OperationT_Simd128ExtractLaneOp,
    OperationT_Simd128LaneMemoryOp, OperationT_Simd128LoadPairDeinterleaveOp, OperationT_Simd128LoadTransformOp,
    OperationT_Simd128MoveLaneOp, OperationT_Simd128ReduceOp, OperationT_Simd128ReplaceLaneOp,
    OperationT_Simd128ShiftOp, OperationT_Simd128ShuffleOp, OperationT_Simd128SplatOp, OperationT_Simd128TernaryOp,
    OperationT_Simd128TestOp, OperationT_Simd128UnaryOp, OperationT_Simd256BinopOp, OperationT_Simd256ConstantOp,
    OperationT_Simd256Extract128LaneOp, OperationT_Simd256LoadTransformOp, OperationT_Simd256ShiftOp,
    OperationT_Simd256ShufdOp, OperationT_Simd256ShufpsOp, OperationT_Simd256SplatOp, OperationT_Simd256TernaryOp,
    OperationT_Simd256UnaryOp, OperationT_Simd256UnpackOp, OperationT_SimdPack128To256Op,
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
    OverflowCheckedBinopOp, OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOp_Kind,
    ParameterOp, PauseOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProcessWasmArgumentOp, ProjectionOp, RetainOp,
    ReturnOp, RootConstantOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOp_Mode, SaturatedUint8, SelectOp,
    SelectOp_Implementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOp_Kind,
    Simd128BinopOp, Simd128BinopOp_Kind, Simd128ConstantOp, Simd128ExtractLaneOp, Simd128ExtractLaneOp_Kind,
    Simd128LaneMemoryOp, Simd128LaneMemoryOp_LaneKind, Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp,
    Simd128LoadPairDeinterleaveOp_Kind, Simd128LoadTransformOp, Simd128LoadTransformOp_TransformKind,
    Simd128MoveLaneOp, Simd128ReduceOp, Simd128ReduceOp_Kind, Simd128ReplaceLaneOp, Simd128ReplaceLaneOp_Kind,
    Simd128ShiftOp, Simd128ShiftOp_Kind, Simd128ShuffleOp, Simd128ShuffleOp_Kind, Simd128SplatOp, Simd128SplatOp_Kind,
    Simd128TernaryOp, Simd128TernaryOp_Kind, Simd128TestOp, Simd128TestOp_Kind, Simd128UnaryOp, Simd128UnaryOp_Kind,
    Simd256BinopOp, Simd256BinopOp_Kind, Simd256ConstantOp, Simd256Extract128LaneOp, Simd256LoadTransformOp,
    Simd256LoadTransformOp_TransformKind, Simd256ShiftOp, Simd256ShiftOp_Kind, Simd256ShufdOp, Simd256ShufpsOp,
    Simd256SplatOp, Simd256SplatOp_Kind, Simd256TernaryOp, Simd256TernaryOp_Kind, Simd256UnaryOp, Simd256UnaryOp_Kind,
    Simd256UnpackOp, Simd256UnpackOp_Kind, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp,
    StoreDataViewElementOp, StoreMessageOp, StoreOp, StoreTypedElementOp, StringAsWtf16Op, StringAtOp, StringAtOp_Kind,
    StringComparisonOp, StringComparisonOp_Kind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp,
    StringLengthOp, StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringPrepareForGetCodeUnitOp,
    StringSliceOp, StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOp_Kind, StructAtomicRMWOp, StructGetOp,
    StructSetOp, StructSetOp_Kind, SwitchOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOp_Kind, TailCallOp,
    ToNumberOrNumericOp, TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOp_Kind,
    TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOp_InputAssumptions, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOp_Kind, TypedArrayLengthOp, UnreachableOp,
    WasmAllocateArrayOp, WasmAllocateStructOp, WasmFXArgBufferOp, WasmIncCoverageCounterOp, WasmRefFuncOp,
    WasmStackCheckOp, WasmTrapOp, WasmTypeAnnotationOp, WasmTypeCastOp, WasmTypeCheckOp, WeakCollectionGetOp,
    Word32PairBinopOp, Word32PairBinopOp_Kind, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOp_Kind,
    Word64MulWideOp, Word64MulWideOp_Kind, WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOp_Kind, WordBinopOp,
    WordBinopOp_Kind, WordUnaryOp, WordUnaryOp_Kind, op_shl_BlockIndex, op_shl_Operation_ref,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::sidetable::{
    GrowingOpIndexSidetable_BlockIndex, GrowingOpIndexSidetable_OpIndex, GrowingOpIndexSidetable_SourcePosition,
    GrowingOpIndexSidetable_Type, GrowingSidetable_BlockIndex_OpIndex, GrowingSidetable_OpIndex_OpIndex,
    GrowingSidetable_SourcePosition_OpIndex, GrowingSidetable_Type_OpIndex,
};
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::CheckMapsFlags;
use crate::src::copies::base::iterator::{
    DerefPtrIterator_Block, DerefPtrIterator_const_Block, iterator_range_2d0e, iterator_range_DerefPtrIterator_Block,
    iterator_range_DerefPtrIterator_const_Block, iterator_range_OpIndexIterator, iterator_range_b68d,
};
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__algorithm::copy::__Cr_copy_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_128_bdf63;
use crate::src::copies::lib::__algorithm::reverse::reverse_Block_ptr_ptr;
use crate::src::copies::lib::__algorithm::upper_bound::{upper_bound_1321, upper_bound_7b3b};
use crate::src::copies::lib::__iterator::prev::prev_const_Block_ptr_ptr_0;
use crate::src::copies::lib::__new::launder::{launder_Operation, launder_const_Operation};
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::copies::lib::__utility::swap::{
    swap_5126, swap_OperationBuffer, swap_Vector_Block_ptr, swap_ZoneVector_Block_ptr, swap_Zone_ptr,
};
use crate::src::copies::lib::__vector::vector::vector_const_i8_ptr;
use crate::src::copies::lib::array::{array_u8_16, array_u8_32};
use crate::src::copies::lib::initializer_list::initializer_list_OpIndex;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_1128;
use crate::src::handles::handles::{Handle_FeedbackCell, Handle_HeapObject};
use crate::src::handles::maybe_handles::MaybeHandle_Map;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::objects::Object_Conversion;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::PrintF;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::{ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32, ZoneVector_Block_ptr};

impl Block {
    // PrintDominatorTree prints the dominator tree in a format that looks like:
    //
    //    0
    //    ╠ 1
    //    ╠ 2
    //    ╠ 3
    //    ║ ╠ 4
    //    ║ ║ ╠ 5
    //    ║ ║ ╚ 6
    //    ║ ╚ 7
    //    ║   ╠ 8
    //    ║   ╚ 16
    //    ╚ 17
    //
    // Where the numbers are the IDs of the Blocks.
    // Doing so is mostly straight forward, with the subtelty that we need to know
    // where to put "║" symbols (eg, in from of "╠ 5" above). The logic to do this
    // is basically: "if the current node is not the last of its siblings, then,
    // when going down to print its content, we add a "║" in front of each of its
    // children; otherwise (current node is the last of its siblings), we add a
    // blank space " " in front of its children". We maintain this information
    // using a stack (implemented with a std::vector).
    pub unsafe fn PrintDominatorTree(this: *const Self, tree_symbols: *mut vector_const_i8_ptr, has_next: bool) {
        // Printing the current node.
        if vector_const_i8_ptr::empty(tree_symbols) {
            // This node is the root of the tree.
            PrintF(c"B%d\n".as_ptr(), rt::va!(Self::index(this).id()));
            vector_const_i8_ptr::__Cr_push_back_i8_ptr_ref_1e36c(tree_symbols, &mut rt::EMPTY.as_ptr());
        } else {
            // This node is not the root of the tree; we start by printing the
            // connectors of the previous levels.
            for s in
                rt::values(vector_const_i8_ptr::begin(tree_symbols).__i_, vector_const_i8_ptr::end(tree_symbols).__i_)
            {
                PrintF(c"%s".as_ptr(), rt::va!(s));
            }
            // Then, we print the node id, preceeded by a ╠ or ╚ connector.
            let tree_connector_symbol =
                if has_next { c"╠".as_ptr() as *const [i8; 4] } else { c"╚".as_ptr() as *const [i8; 4] } as *const i8;
            PrintF(c"%s B%d\n".as_ptr(), rt::va!(tree_connector_symbol, Self::index(this).id()));
            // And we add to the stack a connector to continue this path (if needed)
            // while printing the current node's children.
            let tree_cont_symbol: *const i8 = if has_next { c"║ ".as_ptr() } else { c"  ".as_ptr() };
            vector_const_i8_ptr::__Cr_push_back_i8_ptr_ref_6571c(tree_symbols, &raw const tree_cont_symbol);
        }
        // Recursively printing the children of this node.
        rt::large!(children, SmallVector_Block_ptr_8);
        DominatorForwardTreeNode_Block::Children(children, this as *const DominatorForwardTreeNode_Block);
        let _children = rt::guard(children);
        for child in rt::values(SmallVector_Block_ptr_8::begin(children), SmallVector_Block_ptr_8::end(children)) {
            {
                rt::temp!(t_1, vector_const_i8_ptr);
                vector_const_i8_ptr::ctor(t_1.p(), tree_symbols);
                Self::PrintDominatorTree(child, t_1.live(), child != *SmallVector_Block_ptr_8::back(children));
            }
        }
        // Removing from the stack the "║" or " " corresponding to this node.
        vector_const_i8_ptr::pop_back(tree_symbols);
    }
}

pub unsafe fn op_shl_PrintAsBlockHeader(os: *mut ostream, block_header: PrintAsBlockHeader) -> *mut ostream {
    let block: *const Block = block_header.block;
    op_shl_BlockIndex(
        op_shl_char_traits_i8_i8_ptr(op_shl(os, &Block::kind(block)), c" ".as_ptr()),
        block_header.block_id,
    );
    if block_header.has_profile {
        ostream::op_shl_usize(
            op_shl_char_traits_i8_i8_ptr(os, c" PGO Execution Count:".as_ptr()),
            Block::pgo_execution_count(block),
        );
    }
    if {
        rt::large_temp!(t_1, SmallVector_Block_ptr_8);
        Block::Predecessors(t_1.p(), block);
        !SmallVector_Block_ptr_8::empty(t_1.live())
    } {
        op_shl_char_traits_i8_i8_ptr(os, c" <- ".as_ptr());
        let mut first: bool = true;
        {
            rt::large!(range_1, SmallVector_Block_ptr_8);
            Block::Predecessors(range_1, block);
            let ___range4 = rt::guard(range_1);
            for at_1 in rt::each(SmallVector_Block_ptr_8::begin(range_1), SmallVector_Block_ptr_8::end(range_1)) {
                let pred = *at_1 as *const Block;
                if !first {
                    op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr());
                }
                op_shl_BlockIndex(os, Block::index(pred));
                first = false;
            }
        }
    }
    os
}

pub unsafe fn op_shl_Graph_ref(os: *mut ostream, graph: *const Graph) -> *mut ostream {
    let range_1 = Graph::blocks_const(graph);
    let mut begin_1: DerefPtrIterator_const_Block = range_1.begin();
    let end_1: DerefPtrIterator_const_Block = range_1.end();
    while !begin_1.op_eq(end_1) {
        let block: *const Block = begin_1.op_deref();
        op_shl_char_traits_i8_i8_ptr(
            op_shl_PrintAsBlockHeader(
                op_shl_char_traits_i8_i8_ptr(os, c"\n".as_ptr()),
                PrintAsBlockHeader::new(block, Graph::has_profile(graph)),
            ),
            c"\n".as_ptr(),
        );
        let range_2 = Graph::operations_const(graph, block);
        let mut begin_2 = iterator_range_b68d::begin(&raw const range_2);
        let end_2 = iterator_range_b68d::end(&raw const range_2);
        while begin_2.op_ne(end_2) {
            let op: *const Operation = Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_2);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_Operation_ref(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(op_shl_i8_char_traits_i8(os, setw(5)), Graph::Index(graph, op).id()),
                        c": ".as_ptr(),
                    ),
                    op,
                ),
                c"\n".as_ptr(),
            );
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_2);
        }
        DerefPtrIterator_const_Block::op_inc(&raw mut begin_1);
    }
    os
}

pub unsafe fn op_shl(os: *mut ostream, kind: *const Block_Kind) -> *mut ostream {
    match *kind {
        block_kind::kLoopHeader => return op_shl_char_traits_i8_i8_ptr(os, c"LOOP".as_ptr()),
        block_kind::kMerge => return op_shl_char_traits_i8_i8_ptr(os, c"MERGE".as_ptr()),
        block_kind::kBranchTarget => return op_shl_char_traits_i8_i8_ptr(os, c"BLOCK".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

// `OperationBuffer` is a growable, Zone-allocated buffer to store Turboshaft
// operations. It is part of a `Graph`.
// The buffer can be seen as an array of 8-byte `OperationStorageSlot` values.
// The structure is append-only, that is, we only add operations at the end.
// There are rare cases (i.e., loop phis) where we overwrite an existing
// operation, but only if we can guarantee that the new operation is not bigger
// than the operation we overwrite.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationBuffer {
    pub zone_: *mut Zone,
    pub begin_: *mut usize,
    pub end_: *mut usize,
    pub end_cap_: *mut usize,
    pub operation_sizes_: *mut u16,
}

// A `ReplaceScope` is to overwrite an existing operation.
// It moves the end-pointer temporarily so that the next emitted operation
// overwrites an old one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationBuffer_ReplaceScope {
    pub buffer_: *mut OperationBuffer,
    pub replaced_: OpIndex,
    pub old_end_: *mut usize,
    pub old_slot_count_: u16,
}

impl rt::Destroy for OperationBuffer_ReplaceScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut OperationBuffer_ReplaceScope) { OperationBuffer_ReplaceScope::dtor(this) }
}

impl OperationBuffer_ReplaceScope {
    #[inline]
    pub unsafe fn new(buffer: *mut OperationBuffer, replaced: OpIndex) -> Self {
        let this = Self {
            buffer_: buffer,
            replaced_: replaced,
            old_end_: (*buffer).end_,
            old_slot_count_: OperationBuffer::SlotCount(buffer, replaced),
        };
        (*this.buffer_).end_ = OperationBuffer::Get(this.buffer_, replaced);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).buffer_).end_ = (*this).old_end_;
        // Preserve the original operation size in case it has become smaller.
        *(*(*this).buffer_).operation_sizes_.offset((*this).replaced_.id() as isize) = (*this).old_slot_count_;
        *(*(*this).buffer_).operation_sizes_.offset(
            OpIndex::new_u32(
                (*this)
                    .replaced_
                    .offset()
                    .wrapping_add(((*this).old_slot_count_ as u32).wrapping_mul(size_of::<usize>() as u32)),
            )
            .id()
            .wrapping_sub(1) as isize,
        ) = (*this).old_slot_count_;
    }
}

impl OperationBuffer {
    #[inline]
    pub unsafe fn new(zone: *mut Zone, initial_capacity: usize) -> Self {
        let mut this = Self {
            zone_: zone,
            begin_: std::ptr::null_mut::<usize>(),
            end_: std::ptr::null_mut::<usize>(),
            end_cap_: std::ptr::null_mut::<usize>(),
            operation_sizes_: std::ptr::null_mut::<u16>(),
        };
        this.end_ = Zone::AllocateArray_usize_usize_array(this.zone_, initial_capacity);
        this.begin_ = this.end_;
        this.operation_sizes_ =
            Zone::AllocateArray_u16_u16_array(this.zone_, initial_capacity.wrapping_add(1) / kSlotsPerId);
        this.end_cap_ = this.begin_.add(initial_capacity);
        this
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, slot_count: usize) -> *mut usize {
        if (rt::ptr_diff((*this).end_cap_, (*this).end_) as usize) < slot_count {
            Self::Grow(this, (Self::capacity(this) as usize).wrapping_add(slot_count));
        }
        let result = (*this).end_;
        (*this).end_ = (*this).end_.add(slot_count);
        let idx = Self::Index(this, result);
        // Store the size in both for the first and last id corresponding to the new
        // operation. This enables iteration in both directions. The two id's are
        // the same if the operation is small.
        *(*this).operation_sizes_.offset(idx.id() as isize) = slot_count as u16;
        *(*this).operation_sizes_.offset(
            OpIndex::new_u32(idx.offset().wrapping_add((slot_count as u32).wrapping_mul(size_of::<usize>() as u32)))
                .id()
                .wrapping_sub(1) as isize,
        ) = slot_count as u16;
        result
    }

    #[inline]
    pub unsafe fn RemoveLast(this: *mut Self) {
        let slot_count = *(*this).operation_sizes_.offset(Self::EndIndex(this).id().wrapping_sub(1) as isize) as usize;
        (*this).end_ = (*this).end_.offset((slot_count as isize).wrapping_neg());
    }

    #[inline]
    pub unsafe fn Index_Operation_ref(this: *const Self, op: *const Operation) -> OpIndex {
        Self::Index(this, op as *const usize)
    }

    #[inline]
    pub unsafe fn Index(this: *const Self, ptr: *const usize) -> OpIndex {
        OpIndex::new_u32((ptr as usize).wrapping_sub((*this).begin_ as usize) as u32)
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self, idx: OpIndex) -> *mut usize {
        ((*this).begin_ as usize).wrapping_add(idx.offset() as usize) as *mut usize
    }

    #[inline]
    pub unsafe fn SlotCount(this: *mut Self, idx: OpIndex) -> u16 {
        *(*this).operation_sizes_.offset(idx.id() as isize)
    }

    #[inline]
    pub unsafe fn Get_const(this: *const Self, idx: OpIndex) -> *const usize {
        ((*this).begin_ as usize).wrapping_add(idx.offset() as usize) as *const usize
    }

    #[inline]
    pub unsafe fn Next(this: *const Self, idx: OpIndex) -> OpIndex {
        let result = OpIndex::new_u32(idx.offset().wrapping_add(
            (*(*this).operation_sizes_.offset(idx.id() as isize) as u32).wrapping_mul(size_of::<usize>() as u32),
        ));
        result
    }

    #[inline]
    pub unsafe fn Previous(this: *const Self, idx: OpIndex) -> OpIndex {
        let result = OpIndex::new_u32(
            idx.offset().wrapping_sub(
                (*(*this).operation_sizes_.offset(idx.id().wrapping_sub(1) as isize) as u32)
                    .wrapping_mul(size_of::<usize>() as u32),
            ),
        );
        result
    }

    // Offset of the first operation.
    #[inline]
    pub unsafe fn BeginIndex(this: *const Self) -> OpIndex { OpIndex::new_u32(0) }

    // One-past-the-end offset.
    #[inline]
    pub unsafe fn EndIndex(this: *const Self) -> OpIndex { Self::Index(this, (*this).end_) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> u32 { rt::ptr_diff((*this).end_, (*this).begin_) as u32 }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 { rt::ptr_diff((*this).end_cap_, (*this).begin_) as u32 }

    #[inline]
    pub unsafe fn Grow(this: *mut Self, min_capacity: usize) {
        let size = Self::size(this) as usize;
        let capacity = Self::capacity(this) as usize;
        let mut new_capacity: usize = 2usize.wrapping_mul(capacity);
        while new_capacity < min_capacity {
            new_capacity = new_capacity.wrapping_mul(2);
        }
        let _cmp = CmpLTImpl_usize_usize(new_capacity, u32::MAX as usize / size_of::<usize>());
        rt::check!(
            _cmp,
            V8_Fatal,
            c"new_capacity < std::numeric_limits<uint32_t>::max() / sizeof(OperationStorageSlot)"
        );
        let new_buffer = Zone::AllocateArray_usize_usize_array((*this).zone_, new_capacity);
        rt::memcpy(
            new_buffer as *mut rt::c_void,
            (*this).begin_ as *const rt::c_void,
            size.wrapping_mul(size_of::<usize>()),
        );
        let new_operation_sizes = Zone::AllocateArray_u16_u16_array((*this).zone_, new_capacity / kSlotsPerId);
        rt::memcpy(
            new_operation_sizes as *mut rt::c_void,
            (*this).operation_sizes_ as *const rt::c_void,
            (size / kSlotsPerId).wrapping_mul(size_of::<u16>()),
        );
        (*this).begin_ = new_buffer;
        (*this).end_ = new_buffer.add(size);
        (*this).end_cap_ = new_buffer.add(new_capacity);
        (*this).operation_sizes_ = new_operation_sizes;
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) { (*this).end_ = (*this).begin_; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DominatorForwardTreeNode_Block {
    pub neighboring_child_: *mut Block,
    pub last_child_: *mut Block,
}

impl DominatorForwardTreeNode_Block {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { neighboring_child_: std::ptr::null_mut::<Block>(), last_child_: std::ptr::null_mut::<Block>() }
    }

    #[inline]
    pub unsafe fn AddChild(this: *mut Self, next: *mut Block) {
        (*next).base.base.neighboring_child_ = (*this).last_child_;
        (*this).last_child_ = next;
    }

    #[inline]
    pub unsafe fn LastChild(self) -> *mut Block { self.last_child_ }

    #[inline]
    pub unsafe fn NeighboringChild(self) -> *mut Block { self.neighboring_child_ }

    #[inline]
    pub unsafe fn Children(ret: *mut SmallVector_Block_ptr_8, this: *const Self) {
        SmallVector_Block_ptr_8::ctor(ret);
        let _result = rt::guard(ret);
        let mut child = (*this).last_child_;
        while !child.is_null() {
            SmallVector_Block_ptr_8::push_back(ret, child);
            child = (*child).base.base.neighboring_child_;
        }
        reverse_Block_ptr_ptr(SmallVector_Block_ptr_8::begin(ret), SmallVector_Block_ptr_8::end(ret));
        _result.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandomAccessStackDominatorNode_Block {
    pub base: DominatorForwardTreeNode_Block,
    // Myers' original datastructure requires to often check jmp_->len_, which is
    // not so great on modern computers (memory access, caches & co). To speed up
    // things a bit, we store here jmp_len_.
    pub jmp_len_: i32,
    pub len_: i32,
    pub nxt_: *mut Block,
    pub jmp_: *mut Block,
}

impl RandomAccessStackDominatorNode_Block {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: DominatorForwardTreeNode_Block::new(),
            jmp_len_: 0,
            len_: 0,
            nxt_: std::ptr::null_mut::<Block>(),
            jmp_: std::ptr::null_mut::<Block>(),
        }
    }

    #[inline]
    pub unsafe fn GetDominator(this: *const Self) -> *mut Block { (*this).nxt_ }

    #[inline]
    pub unsafe fn Depth(this: *const Self) -> i32 { (*this).len_ }
}

// A simple iterator to walk over the predecessors of a block. Note that the
// iteration order is reversed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredecessorIterator {
    pub current_: *const Block,
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn new(block: *const Block) -> Self { Self { current_: block } }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.current_ == other.current_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { !self.op_eq(other) }

    #[inline]
    pub unsafe fn op_deref(self) -> *const Block { self.current_ }
}

// An iterable wrapper for the predecessors of a block.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NeighboringPredecessorIterable {
    pub begin_: *const Block,
}

impl NeighboringPredecessorIterable {
    #[inline]
    pub unsafe fn new(begin: *const Block) -> Self { Self { begin_: begin } }

    #[inline]
    pub unsafe fn begin(self) -> PredecessorIterator { PredecessorIterator::new(self.begin_) }

    #[inline]
    pub unsafe fn end(self) -> PredecessorIterator { PredecessorIterator::new(std::ptr::null::<Block>()) }
}

// A basic block
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Block {
    pub base: RandomAccessStackDominatorNode_Block,
    pub kind_: Block_Kind,
    pub begin_: OpIndex,
    pub end_: OpIndex,
    pub index_: BlockIndex,
    pub last_predecessor_: *mut Block,
    pub neighboring_predecessor_: *mut Block,
    pub single_loop_predecessor_: *mut Block,
    pub predecessor_count_: u32,
    pub origin_: *const Block,
    // The {custom_data_} field can be used by algorithms to temporarily store
    // block-specific data. This field is not preserved when constructing a new
    // output graph and algorithms cannot rely on this field being properly reset
    // after previous uses.
    pub custom_data_: u32,
    pub pgo_execution_count_: usize,
}

pub type Block_Kind = u8;
pub mod block_kind {
    pub const kMerge: u8 = 0;
    pub const kLoopHeader: u8 = 1;
    pub const kBranchTarget: u8 = 2;
}

impl Block {
    #[inline]
    pub unsafe fn new(kind: Block_Kind) -> Self {
        Self {
            base: RandomAccessStackDominatorNode_Block::new(),
            kind_: kind,
            begin_: OpIndex::Invalid(),
            end_: OpIndex::Invalid(),
            index_: BlockIndex::Invalid(),
            last_predecessor_: std::ptr::null_mut::<Self>(),
            neighboring_predecessor_: std::ptr::null_mut::<Self>(),
            single_loop_predecessor_: std::ptr::null_mut::<Self>(),
            predecessor_count_: 0,
            origin_: std::ptr::null::<Self>(),
            custom_data_: 0,
            pgo_execution_count_: 0,
        }
    }

    #[inline]
    pub unsafe fn IsLoop(this: *const Self) -> bool { (*this).kind_ == block_kind::kLoopHeader }

    #[inline]
    pub unsafe fn IsMerge(this: *const Self) -> bool { (*this).kind_ == block_kind::kMerge }

    #[inline]
    pub unsafe fn IsBranchTarget(this: *const Self) -> bool { (*this).kind_ == block_kind::kBranchTarget }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> Block_Kind { (*this).kind_ }

    #[inline]
    pub unsafe fn SetKind(this: *mut Self, kind: Block_Kind) { (*this).kind_ = kind; }

    #[inline]
    pub unsafe fn index(this: *const Self) -> BlockIndex { (*this).index_ }

    #[inline]
    pub unsafe fn Contains(this: *const Self, op_idx: OpIndex) -> bool {
        (*this).begin_.op_le(op_idx) && op_idx.op_lt((*this).end_)
    }

    #[inline]
    pub unsafe fn IsBound(this: *const Self) -> bool { (*this).index_.op_ne(BlockIndex::Invalid()) }

    #[inline]
    pub unsafe fn Predecessors(ret: *mut SmallVector_Block_ptr_8, this: *const Self) {
        SmallVector_Block_ptr_8::ctor(ret);
        let _result = rt::guard(ret);
        let mut pred = (*this).last_predecessor_;
        while !pred.is_null() {
            SmallVector_Block_ptr_8::push_back(ret, pred);
            pred = (*pred).neighboring_predecessor_;
        }
        reverse_Block_ptr_ptr(SmallVector_Block_ptr_8::begin(ret), SmallVector_Block_ptr_8::end(ret));
        _result.forget();
    }

    // Returns an iterable object (defining begin() and end()) to iterate over the
    // block's predecessors.
    #[inline]
    pub unsafe fn PredecessorsIterable(this: *const Self) -> NeighboringPredecessorIterable {
        NeighboringPredecessorIterable::new((*this).last_predecessor_)
    }

    #[inline]
    pub unsafe fn PredecessorCount(this: *const Self) -> i32 { (*this).predecessor_count_ as i32 }

    pub const kInvalidPredecessorIndex: i32 = -1;
}

pub static Block_kInvalidPredecessorIndex_: rt::Const<i32> = rt::Const::new(Block::kInvalidPredecessorIndex);

impl Block {
    // Returns the index of {target} in the predecessors of the current Block.
    // If {target} is not a direct predecessor, returns -1.
    #[inline]
    pub unsafe fn GetPredecessorIndex(this: *const Self, target: *const Self) -> i32 {
        let mut pred_count: i32 = 0;
        let mut pred_reverse_index: i32 = -1;
        let mut pred = (*this).last_predecessor_;
        while !pred.is_null() {
            if pred as *const Self == target {
                pred_reverse_index = pred_count;
            }
            pred_count = pred_count.wrapping_add(1);
            pred = (*pred).neighboring_predecessor_;
        }
        if pred_reverse_index == -1 {
            return Self::kInvalidPredecessorIndex;
        }
        pred_count.wrapping_sub(pred_reverse_index).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn LastPredecessor(this: *const Self) -> *mut Self { (*this).last_predecessor_ }

    #[inline]
    pub unsafe fn NeighboringPredecessor(this: *const Self) -> *mut Self { (*this).neighboring_predecessor_ }

    #[inline]
    pub unsafe fn HasPredecessors(this: *const Self) -> bool { !(*this).last_predecessor_.is_null() }

    #[inline]
    pub unsafe fn ResetLastPredecessor(this: *mut Self) {
        (*this).last_predecessor_ = std::ptr::null_mut::<Self>();
        (*this).predecessor_count_ = 0;
    }

    #[inline]
    pub unsafe fn ResetAllPredecessors(this: *mut Self) {
        let mut pred = (*this).last_predecessor_;
        (*this).last_predecessor_ = std::ptr::null_mut::<Self>();
        while !(*pred).neighboring_predecessor_.is_null() {
            let tmp = (*pred).neighboring_predecessor_;
            (*pred).neighboring_predecessor_ = std::ptr::null_mut::<Self>();
            pred = tmp;
        }
        (*this).predecessor_count_ = 0;
    }

    #[inline]
    pub unsafe fn single_loop_predecessor(this: *const Self) -> *mut Self { (*this).single_loop_predecessor_ }

    #[inline]
    pub unsafe fn SetSingleLoopPredecessor(this: *mut Self, single_loop_predecessor: *mut Self) {
        (*this).single_loop_predecessor_ = single_loop_predecessor;
    }

    // The block from the previous graph which produced the current block. This
    // has to be updated to be the last block that contributed operations to the
    // current block to ensure that phi nodes are created correctly.
    #[inline]
    pub unsafe fn SetOrigin(this: *mut Self, origin: *const Self) { (*this).origin_ = origin; }

    // The block from the input graph that is equivalent as a predecessor. It is
    // only available for bound blocks and it does *not* refer to an equivalent
    // block as a branch destination.
    #[inline]
    pub unsafe fn OriginForBlockEnd(this: *const Self) -> *const Self { (*this).origin_ }

    #[inline]
    pub unsafe fn OriginForLoopHeader(this: *const Self) -> *const Self { (*this).origin_ }

    #[inline]
    pub unsafe fn IsComplete(this: *const Self) -> bool { (*this).end_.valid() }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> OpIndex { (*this).begin_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> OpIndex { (*this).end_ }

    // Returns an approximation of the number of operations contained in this
    // block, by counting how many slots it contains. Depending on the size of the
    // operations it contains, this could be exactly how many operations it
    // contains, or it could be less.
    #[inline]
    pub unsafe fn OpCountUpperBound(this: *const Self) -> i32 {
        Self::end(this).id().wrapping_sub(Self::begin(this).id()) as i32
    }
}

pub type Block_CustomDataKind = i32;
pub mod block_custom_data_kind {
    pub const kUnset: i32 = 0;
    pub const kPhiInputIndex: i32 = 1;
    pub const kDeferredInSchedule: i32 = 2;
}

impl Block {
    #[inline]
    pub unsafe fn set_custom_data(this: *mut Self, data: u32, kind_for_debug_check: Block_CustomDataKind) {
        (*this).custom_data_ = data;
    }

    #[inline]
    pub unsafe fn get_custom_data(this: *const Self, kind_for_debug_check: Block_CustomDataKind) -> u32 {
        (*this).custom_data_
    }

    #[inline]
    pub unsafe fn set_pgo_execution_count(this: *mut Self, count: usize) { (*this).pgo_execution_count_ = count; }

    #[inline]
    pub unsafe fn pgo_execution_count(this: *const Self) -> usize { (*this).pgo_execution_count_ }

    // AddPredecessor should never be called directly except from Assembler's
    // AddPredecessor and SplitEdge methods, which takes care of maintaining
    // split-edge form.
    #[inline]
    pub unsafe fn AddPredecessor(this: *mut Self, predecessor: *mut Self) {
        (*predecessor).neighboring_predecessor_ = (*this).last_predecessor_;
        (*this).last_predecessor_ = predecessor;
        (*this).predecessor_count_ = (*this).predecessor_count_.wrapping_add(1);
    }
}

impl PredecessorIterator {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current_ = Block::NeighboringPredecessor((*this).current_);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph {
    pub origin_: Graph_Origin,
    pub operations_: OperationBuffer,
    pub bound_blocks_: ZoneVector_Block_ptr,
    // The next two fields essentially form a `ZoneVector` but with pointer
    // stability for the `Block` elements. That is, `all_blocks_` contains
    // pointers to (potentially non-contiguous) Zone-allocated `Block`s.
    // Each pointer in `all_blocks_` points to already allocated space, but they
    // are only properly value-initialized up to index `next_block_`.
    pub all_blocks_: Vector_Block_ptr,
    pub next_block_: usize,
    pub op_to_block_: GrowingOpIndexSidetable_BlockIndex,
    // When `ReorderBlocks` is called, `block_permutation_` contains the original
    // order of blocks in order to provide a proper OpIndex->Block mapping for
    // `BlockOf`. In non-reordered graphs, this vector is empty.
    pub block_permutation_: ZoneVector_Block_ptr,
    pub graph_zone_: *mut Zone,
    pub source_positions_: GrowingOpIndexSidetable_SourcePosition,
    pub operation_origins_: GrowingOpIndexSidetable_OpIndex,
    pub dominator_tree_depth_: u32,
    // {max_merge_pred_count_} stores the maximum number of predecessors that any
    // Merge in the graph has.
    pub max_merge_pred_count_: u32,
    pub operation_types_: GrowingOpIndexSidetable_Type,
    pub companion_: *mut Graph,
    pub has_profile_: bool,
    pub loop_unrolling_analyzer_: *mut LoopUnrollingAnalyzer,
    // {stack_checks_to_remove_} contains the BlockIndex of loop headers whose
    // stack checks should be removed.
    // TODO(dmercadier): using the Zone for a resizable structure is not great
    // (because it tends to waste memory), but using a newed/malloced structure in
    // the Graph means that we have to remember to delete/free it, which isn't
    // convenient, because Zone memory typically isn't manually deleted (and the
    // Graph thus isn't). Still, it's probably not a big deal, because
    // {stack_checks_to_remove_} should never contain more than a handful of
    // items, and thus shouldn't waste too much memory.
    pub stack_checks_to_remove_: ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32,
}

pub type Graph_Origin = i32;
pub mod graph_origin {
    pub const kInvalid: i32 = 0;
    pub const kCreatedFromTurbofan: i32 = 1;
    pub const kCreatedFromMaglev: i32 = 2;
    pub const kPureTurboshaft: i32 = 3;
}

impl Graph {
    // A big initial capacity prevents many growing steps. It also makes sense
    // because the graph and its memory is recycled for following phases.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, graph_zone: *mut Zone, origin: Graph_Origin, initial_capacity: usize) {
        (*this).origin_ = origin;
        (*this).operations_ = OperationBuffer::new(graph_zone, initial_capacity);
        (*this).bound_blocks_ = ZoneVector_Block_ptr::new(graph_zone);
        (*this).all_blocks_ = Vector_Block_ptr::new();
        (*this).next_block_ = 0;
        (*this).op_to_block_ = GrowingOpIndexSidetable_BlockIndex::new(graph_zone, this);
        (*this).block_permutation_ = ZoneVector_Block_ptr::new(graph_zone);
        (*this).graph_zone_ = graph_zone;
        (*this).source_positions_ = GrowingOpIndexSidetable_SourcePosition::new(graph_zone, this);
        (*this).operation_origins_ = GrowingOpIndexSidetable_OpIndex::new(graph_zone, this);
        (*this).dominator_tree_depth_ = 0;
        (*this).max_merge_pred_count_ = 0;
        (*this).operation_types_ = GrowingOpIndexSidetable_Type::new(graph_zone, this);
        (*this).companion_ = std::ptr::null_mut::<Self>();
        (*this).has_profile_ = false;
        (*this).loop_unrolling_analyzer_ = std::ptr::null_mut::<LoopUnrollingAnalyzer>();
        ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32::ctor_Zone_ptr(
            &raw mut (*this).stack_checks_to_remove_,
            graph_zone,
            0,
        );
    }

    // Reset the graph to recycle its memory.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        OperationBuffer::Reset(&raw mut (*this).operations_);
        ZoneVector_Block_ptr::clear(&raw mut (*this).bound_blocks_);
        // No need to explicitly reset `all_blocks_`, since we will placement-new
        // new blocks into it, reusing the already allocated backing storage.
        (*this).next_block_ = 0;
        GrowingSidetable_BlockIndex_OpIndex::Reset(&raw mut (*this).op_to_block_.base);
        ZoneVector_Block_ptr::clear(&raw mut (*this).block_permutation_);
        GrowingSidetable_SourcePosition_OpIndex::Reset(&raw mut (*this).source_positions_.base);
        GrowingSidetable_OpIndex_OpIndex::Reset(&raw mut (*this).operation_origins_.base);
        GrowingSidetable_Type_OpIndex::Reset(&raw mut (*this).operation_types_.base);
        (*this).dominator_tree_depth_ = 0;
        (*this).max_merge_pred_count_ = 0;
    }

    #[inline(always)]
    pub unsafe fn Get_const(this: *const Self, i: OpIndex) -> *const Operation {
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr =
            launder_const_Operation(OperationBuffer::Get_const(&raw const (*this).operations_, i) as *const Operation);
        ptr
    }

    #[inline(always)]
    pub unsafe fn Get(this: *mut Self, i: OpIndex) -> *mut Operation {
        // `Operation` contains const fields and can be overwritten with placement
        // new. Therefore, std::launder is necessary to avoid undefined behavior.
        let ptr = launder_Operation(OperationBuffer::Get(&raw mut (*this).operations_, i) as *mut Operation);
        ptr
    }

    #[inline]
    pub unsafe fn KillOperation(this: *mut Self, i: OpIndex) { Self::Replace_DeadOp(this, i); }

    #[inline]
    pub unsafe fn StartBlock(this: *mut Self) -> *mut Block { Self::Get_BlockIndex(this, BlockIndex::new_u32(0)) }

    #[inline]
    pub unsafe fn StartBlock_const(this: *const Self) -> *const Block {
        Self::Get_BlockIndex_const(this, BlockIndex::new_u32(0))
    }

    #[inline]
    pub unsafe fn Get_BlockIndex(this: *mut Self, i: BlockIndex) -> *mut Block {
        *ZoneVector_Block_ptr::op_index(&raw mut (*this).bound_blocks_, i.id() as usize)
    }

    #[inline]
    pub unsafe fn Get_BlockIndex_const(this: *const Self, i: BlockIndex) -> *const Block {
        *ZoneVector_Block_ptr::op_index_const(&raw const (*this).bound_blocks_, i.id() as usize)
    }

    #[inline]
    pub unsafe fn Index(this: *const Self, op: *const Operation) -> OpIndex {
        let result = OperationBuffer::Index_Operation_ref(&raw const (*this).operations_, op);
        result
    }

    #[inline]
    pub unsafe fn BlockOf(this: *const Self, index: OpIndex) -> BlockIndex {
        let mut it = std::ptr::null::<*mut Block>();
        if ZoneVector_Block_ptr::empty(&raw const (*this).block_permutation_) {
            it = upper_bound_7b3b(
                ZoneVector_Block_ptr::begin_const(&raw const (*this).bound_blocks_),
                ZoneVector_Block_ptr::end_const(&raw const (*this).bound_blocks_),
                &raw const index,
                Graph_BlockOf_Lambda_686 { _empty: 0 },
            );
        } else {
            it = upper_bound_1321(
                ZoneVector_Block_ptr::begin_const(&raw const (*this).block_permutation_),
                ZoneVector_Block_ptr::end_const(&raw const (*this).block_permutation_),
                &raw const index,
                Graph_BlockOf_Lambda_691 { _empty: 0 },
            );
        }
        it = prev_const_Block_ptr_ptr_0(it);
        Block::index(*it)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_BlockOf_Lambda_686 {
    pub _empty: u8,
}

impl Graph_BlockOf_Lambda_686 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool { value.op_lt((*b).begin_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_BlockOf_Lambda_691 {
    pub _empty: u8,
}

impl Graph_BlockOf_Lambda_691 {
    #[inline]
    pub unsafe fn call(this: *const Self, value: OpIndex, b: *const Block) -> bool { value.op_lt((*b).begin_) }
}

impl Graph {
    #[inline]
    pub unsafe fn SetBlockOf(this: *mut Self, block: BlockIndex, op: OpIndex) {
        *GrowingOpIndexSidetable_BlockIndex::op_index(&raw mut (*this).op_to_block_, op) = block;
    }

    #[inline]
    pub unsafe fn BlockIndexOf(this: *const Self, op: OpIndex) -> BlockIndex {
        *GrowingOpIndexSidetable_BlockIndex::op_index_const(&raw const (*this).op_to_block_, op)
    }

    #[inline]
    pub unsafe fn BlockIndexOf_Operation_ref(this: *const Self, op: *const Operation) -> BlockIndex {
        *GrowingOpIndexSidetable_BlockIndex::op_index_const(&raw const (*this).op_to_block_, Self::Index(this, op))
    }

    #[inline]
    pub unsafe fn NextIndex(this: *const Self, idx: OpIndex) -> OpIndex {
        let next = OperationBuffer::Next(&raw const (*this).operations_, idx);
        next
    }

    #[inline]
    pub unsafe fn PreviousIndex(this: *const Self, idx: OpIndex) -> OpIndex {
        let prev = OperationBuffer::Previous(&raw const (*this).operations_, idx);
        prev
    }

    #[inline]
    pub unsafe fn LastOperation(this: *const Self) -> OpIndex {
        Self::PreviousIndex(this, Self::next_operation_index(this))
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, slot_count: usize) -> *mut usize {
        OperationBuffer::Allocate(&raw mut (*this).operations_, slot_count)
    }

    #[inline]
    pub unsafe fn RemoveLast(this: *mut Self) {
        Self::DecrementInputUses(this, iterator_range_2d0e::rbegin(&Self::AllOperations(this)).op_deref());
        OperationBuffer::RemoveLast(&raw mut (*this).operations_);
    }

    #[inline(always)]
    pub unsafe fn Add_AbortCSADcheckOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut AbortCSADcheckOp {
        let op: *mut AbortCSADcheckOp = FixedArityOperationT_1_AbortCSADcheckOp::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_AbortCSADcheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AllocateOp_6230(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> *mut AllocateOp {
        let op: *mut AllocateOp =
            FixedArityOperationT_1_AllocateOp::New_ShadowyOpIndex_d2a1(this, args, args_2, args_3);
        Self::IncrementInputUses_AllocateOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_3f23(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: SharedFlag,
        args_3: bool,
    ) -> *mut AnyConvertExternOp {
        let op: *mut AnyConvertExternOp =
            FixedArityOperationT_1_AnyConvertExternOp::New_ShadowyOpIndex_SharedFlag_bool(this, args, args_2, args_3);
        Self::IncrementInputUses_AnyConvertExternOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArgumentsLengthOp_Kind_i32(
        this: *mut Self,
        args: ArgumentsLengthOp_Kind,
        args_2: i32,
    ) -> *mut ArgumentsLengthOp {
        let op: *mut ArgumentsLengthOp = FixedArityOperationT_0_ArgumentsLengthOp::New_Kind_i32(this, args, args_2);
        Self::IncrementInputUses_ArgumentsLengthOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayAtomicRMWOp_f7ab(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op: *mut ArrayAtomicRMWOp = ArrayAtomicRMWOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            args_2.to_V_Word32_Word32(),
            args_3.base,
            OptionalV_Any::new_OptionalOpIndex(args_4),
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_ArrayAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayAtomicRMWOp_288c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalV_Any,
        args_5: AtomicRMWOp_BinOp,
        args_6: ValueType,
        args_7: SharedFlag,
        args_8: AtomicMemoryOrder,
    ) -> *mut ArrayAtomicRMWOp {
        let op: *mut ArrayAtomicRMWOp = ArrayAtomicRMWOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            args_2.to_V_Word32_Word32(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_ArrayAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayGetOp_8820(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: *const ArrayType,
        args_4: bool,
        args_5: optional_AtomicMemoryOrder,
        args_6: SharedFlag,
    ) -> *mut ArrayGetOp {
        let op: *mut ArrayGetOp = FixedArityOperationT_2_ArrayGetOp::New_ShadowyOpIndex_cdd5(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::IncrementInputUses_ArrayGetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayLengthOp_7d6e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> *mut ArrayLengthOp {
        let op: *mut ArrayLengthOp = ArrayLengthOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            OptionalV_EagerFrameState::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
        );
        Self::IncrementInputUses_ArrayLengthOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArrayLengthOp_3137(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_EagerFrameState,
        args_3: CheckForNull,
        args_4: SharedFlag,
    ) -> *mut ArrayLengthOp {
        let op: *mut ArrayLengthOp = ArrayLengthOp::New(
            this,
            args.to_V_Union_WasmArray_WasmNull_Union_WasmArray_WasmNull(),
            args_2,
            args_3,
            args_4,
        );
        Self::IncrementInputUses_ArrayLengthOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ArraySetOp_af34(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ValueType,
        args_5: SharedFlag,
        args_6: optional_AtomicMemoryOrder,
        args_7: WriteBarrierKind,
        args_8: ArraySetOp_Kind,
    ) -> *mut ArraySetOp {
        let op: *mut ArraySetOp = FixedArityOperationT_3_ArraySetOp::New_ShadowyOpIndex_9428(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        Self::IncrementInputUses_ArraySetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AssertNotNullOp_2ce3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ValueType,
        args_4: TrapId,
    ) -> *mut AssertNotNullOp {
        let op: *mut AssertNotNullOp = AssertNotNullOp::New(
            this,
            args.to_V_Object_Object(),
            OptionalV_EagerFrameState::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
        );
        Self::IncrementInputUses_AssertNotNullOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AssertNotNullOp_0369(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_EagerFrameState,
        args_3: ValueType,
        args_4: TrapId,
    ) -> *mut AssertNotNullOp {
        let op: *mut AssertNotNullOp = AssertNotNullOp::New(this, args.to_V_Object_Object(), args_2, args_3, args_4);
        Self::IncrementInputUses_AssertNotNullOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AssumeMapOp_337b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ZoneCompactSet_MapRef,
    ) -> *mut AssumeMapOp {
        let op: *mut AssumeMapOp = FixedArityOperationT_1_AssumeMapOp::New_ShadowyOpIndex_7ae1(this, args, args_2);
        Self::IncrementInputUses_AssumeMapOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AtomicRMWOp_21bd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        let op: *mut AtomicRMWOp = AtomicRMWOp::New(
            this,
            args.base,
            args_2.to_V_Word64_Word64(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_AtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_AtomicRMWOp_0d83(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> *mut AtomicRMWOp {
        let op: *mut AtomicRMWOp = AtomicRMWOp::New(
            this,
            args.base,
            args_2.to_V_Word64_Word64(),
            args_3.base,
            OptionalOpIndex::new_OpIndex(args_4.base),
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_AtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_7d97(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        let op: *mut AtomicWord32PairOp = AtomicWord32PairOp::New(
            this,
            args.to_V_Word64_Word64(),
            OptionalV_Word64::new_OptionalOpIndex(args_2),
            OptionalV_Word32::new_OptionalOpIndex(args_3),
            OptionalV_Word32::new_OptionalOpIndex(args_4),
            OptionalV_Word32::new_OptionalOpIndex(args_5),
            OptionalV_Word32::new_OptionalOpIndex(args_6),
            args_7,
            args_8,
        );
        Self::IncrementInputUses_AtomicWord32PairOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_3fe6(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_Word64,
        args_3: OptionalV_Word32,
        args_4: OptionalV_Word32,
        args_5: OptionalV_Word32,
        args_6: OptionalV_Word32,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> *mut AtomicWord32PairOp {
        let op: *mut AtomicWord32PairOp = AtomicWord32PairOp::New(
            this,
            args.to_V_Word64_Word64(),
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_AtomicWord32PairOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_BigIntBinopOp_f538(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: BigIntBinopOp_Kind,
    ) -> *mut BigIntBinopOp {
        let op: *mut BigIntBinopOp =
            FixedArityOperationT_3_BigIntBinopOp::New_ShadowyOpIndex_5236(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_BigIntBinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_407e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: BigIntComparisonOp_Kind,
    ) -> *mut BigIntComparisonOp {
        let op: *mut BigIntComparisonOp =
            FixedArityOperationT_2_BigIntComparisonOp::New_ShadowyOpIndex_e82f(this, args, args_2, args_3);
        Self::IncrementInputUses_BigIntComparisonOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_BigIntUnaryOp_99aa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: BigIntUnaryOp_Kind,
    ) -> *mut BigIntUnaryOp {
        let op: *mut BigIntUnaryOp = FixedArityOperationT_1_BigIntUnaryOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_BigIntUnaryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_2d2e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut BitcastWord32PairToFloat64Op {
        let op: *mut BitcastWord32PairToFloat64Op =
            FixedArityOperationT_2_BitcastWord32PairToFloat64Op::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_BitcastWord32PairToFloat64Op(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_BranchOp_2bdb(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> *mut BranchOp {
        let op: *mut BranchOp =
            FixedArityOperationT_1_BranchOp::New_ShadowyOpIndex_c762(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_BranchOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CallOp_4e46(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_LazyFrameState,
        args_3: ShadowyOpIndexVectorWrapper,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> *mut CallOp {
        let op: *mut CallOp = CallOp::New(
            this,
            args.to_V_CallTarget_CallTarget(),
            args_2,
            args_3.to_Vector_const_OpIndex(),
            args_4,
            args_5,
        );
        Self::IncrementInputUses_CallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CatchBlockBeginOp(this: *mut Self) -> *mut CatchBlockBeginOp {
        let op: *mut CatchBlockBeginOp = FixedArityOperationT_0_CatchBlockBeginOp::New(this);
        Self::IncrementInputUses_CatchBlockBeginOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_5e98(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: FloatRepresentation,
    ) -> *mut ChangeOp {
        let op: *mut ChangeOp =
            FixedArityOperationT_1_ChangeOp::New_ShadowyOpIndex_6220(this, args, args_2, args_3, args_4, args_5);
        Self::IncrementInputUses_ChangeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_5301(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> *mut ChangeOp {
        let op: *mut ChangeOp =
            FixedArityOperationT_1_ChangeOp::New_ShadowyOpIndex_c761(this, args, args_2, args_3, args_4, args_5);
        Self::IncrementInputUses_ChangeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_4b25(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> *mut ChangeOp {
        let op: *mut ChangeOp =
            FixedArityOperationT_1_ChangeOp::New_ShadowyOpIndex_4853(this, args, args_2, args_3, args_4, args_5);
        Self::IncrementInputUses_ChangeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_b974(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> *mut ChangeOp {
        let op: *mut ChangeOp =
            FixedArityOperationT_1_ChangeOp::New_ShadowyOpIndex_9380(this, args, args_2, args_3, args_4, args_5);
        Self::IncrementInputUses_ChangeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOp_01d1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> *mut ChangeOp {
        let op: *mut ChangeOp =
            FixedArityOperationT_1_ChangeOp::New_ShadowyOpIndex_f50c(this, args, args_2, args_3, args_4, args_5);
        Self::IncrementInputUses_ChangeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ChangeOrDeoptOp_1fb4(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ChangeOrDeoptOp_Kind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> *mut ChangeOrDeoptOp {
        let op: *mut ChangeOrDeoptOp =
            FixedArityOperationT_2_ChangeOrDeoptOp::New_ShadowyOpIndex_febc(this, args, args_2, args_3, args_4, args_5);
        Self::IncrementInputUses_ChangeOrDeoptOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_acda(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut CheckEqualsInternalizedStringOp {
        let op: *mut CheckEqualsInternalizedStringOp =
            FixedArityOperationT_3_487d::New_ShadowyOpIndex_6349(this, args, args_2, args_3);
        Self::IncrementInputUses_CheckEqualsInternalizedStringOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckExceptionOp_07ee(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: Vector_EffectHandler,
    ) -> *mut CheckExceptionOp {
        let op: *mut CheckExceptionOp =
            FixedArityOperationT_1_CheckExceptionOp::New_ShadowyOpIndex_7fdb(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_CheckExceptionOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_217b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> *mut CheckHomomorphicOp {
        let op: *mut CheckHomomorphicOp = FixedArityOperationT_2_CheckHomomorphicOp::New_ShadowyOpIndex_1985(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::IncrementInputUses_CheckHomomorphicOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_8415(this: *mut Self, args: ShadowyOpIndex, args_2: NodeType) -> *mut CheckMaglevTypeOp {
        let op: *mut CheckMaglevTypeOp =
            FixedArityOperationT_1_CheckMaglevTypeOp::New_ShadowyOpIndex_NodeType(this, args, args_2);
        Self::IncrementInputUses_CheckMaglevTypeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckMapsOp_665d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet_MapRef,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op: *mut CheckMapsOp = CheckMapsOp::New(
            this,
            args.to_V_HeapObject_HeapObject(),
            args_2.to_V_EagerFrameState_EagerFrameState(),
            OptionalV_Map::new_OptionalOpIndex(args_3),
            args_4,
            args_5,
            args_6,
        );
        Self::IncrementInputUses_CheckMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckMapsOp_1aac(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV_Map,
        args_4: ZoneCompactSet_MapRef,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> *mut CheckMapsOp {
        let op: *mut CheckMapsOp = CheckMapsOp::New(
            this,
            args.to_V_HeapObject_HeapObject(),
            args_2.to_V_EagerFrameState_EagerFrameState(),
            args_3,
            args_4,
            args_5,
            args_6,
        );
        Self::IncrementInputUses_CheckMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_447d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> *mut CheckTurboshaftTypeOfOp {
        let op: *mut CheckTurboshaftTypeOfOp =
            FixedArityOperationT_1_CheckTurboshaftTypeOfOp::New_ShadowyOpIndex_4fb7(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_CheckTurboshaftTypeOfOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CheckedClosureOp_e600(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Handle_FeedbackCell,
    ) -> *mut CheckedClosureOp {
        let op: *mut CheckedClosureOp =
            FixedArityOperationT_2_CheckedClosureOp::New_ShadowyOpIndex_5ed1(this, args, args_2, args_3);
        Self::IncrementInputUses_CheckedClosureOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CommentOp_const_i8_ptr(this: *mut Self, args: *const i8) -> *mut CommentOp {
        let op: *mut CommentOp = FixedArityOperationT_0_CommentOp::New_const_i8_ptr(this, args);
        Self::IncrementInputUses_CommentOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CompareMapsOp_b9b5(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet_MapRef,
    ) -> *mut CompareMapsOp {
        let op: *mut CompareMapsOp = CompareMapsOp::New(
            this,
            args.to_V_HeapObject_HeapObject(),
            OptionalV_Map::new_OptionalOpIndex(args_2),
            args_3,
        );
        Self::IncrementInputUses_CompareMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_CompareMapsOp_bb57(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_Map,
        args_3: ZoneCompactSet_MapRef,
    ) -> *mut CompareMapsOp {
        let op: *mut CompareMapsOp = CompareMapsOp::New(this, args.to_V_HeapObject_HeapObject(), args_2, args_3);
        Self::IncrementInputUses_CompareMapsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ComparisonOp_afec(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> *mut ComparisonOp {
        let op: *mut ComparisonOp =
            FixedArityOperationT_2_ComparisonOp::New_ShadowyOpIndex_eba0(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_ComparisonOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ComparisonOp_6c8a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> *mut ComparisonOp {
        let op: *mut ComparisonOp =
            FixedArityOperationT_2_ComparisonOp::New_ShadowyOpIndex_e739(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_ComparisonOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ComparisonOp_ff6e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut ComparisonOp {
        let op: *mut ComparisonOp =
            FixedArityOperationT_2_ComparisonOp::New_ShadowyOpIndex_bc76(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_ComparisonOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_u32(this: *mut Self, args: ConstantOp_Kind, args_2: u32) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_u32(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_usize(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_usize(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_b73d(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_ExternalReference(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Float32(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float32,
    ) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_Float32(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Float64(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Float64,
    ) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_Float64(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_a02a(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Handle_HeapObject,
    ) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_Handle_HeapObject(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Tagged_Smi(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Tagged_Smi,
    ) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_Tagged_Smi(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConstantOp_Kind_Storage(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> *mut ConstantOp {
        let op: *mut ConstantOp = FixedArityOperationT_0_ConstantOp::New_Kind_Storage(this, args, args_2);
        Self::IncrementInputUses_ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_b935(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ConvertReceiverMode,
    ) -> *mut ConvertJSPrimitiveToObjectOp {
        let op: *mut ConvertJSPrimitiveToObjectOp =
            FixedArityOperationT_3_ConvertJSPrimitiveToObjectOp::New_ShadowyOpIndex_3a84(
                this, args, args_2, args_3, args_4,
            );
        Self::IncrementInputUses_ConvertJSPrimitiveToObjectOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_43f0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> *mut ConvertJSPrimitiveToUntaggedOp {
        let op: *mut ConvertJSPrimitiveToUntaggedOp =
            FixedArityOperationT_1_ConvertJSPrimitiveToUntaggedOp::New_ShadowyOpIndex_8d5b(this, args, args_2, args_3);
        Self::IncrementInputUses_ConvertJSPrimitiveToUntaggedOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_61ef(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> *mut ConvertJSPrimitiveToUntaggedOrDeoptOp {
        let op: *mut ConvertJSPrimitiveToUntaggedOrDeoptOp =
            FixedArityOperationT_2_951e::New_ShadowyOpIndex_25d9(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::IncrementInputUses_b13b(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ConvertOp_7b87(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> *mut ConvertOp {
        let op: *mut ConvertOp =
            FixedArityOperationT_1_ConvertOp::New_ShadowyOpIndex_Kind_Kind(this, args, args_2, args_3);
        Self::IncrementInputUses_ConvertOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4dd8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> *mut ConvertUntaggedToJSPrimitiveOp {
        let op: *mut ConvertUntaggedToJSPrimitiveOp =
            FixedArityOperationT_1_ConvertUntaggedToJSPrimitiveOp::New_ShadowyOpIndex_b488(
                this, args, args_2, args_3, args_4, args_5,
            );
        Self::IncrementInputUses_ConvertUntaggedToJSPrimitiveOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_0a66(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        args_5: FeedbackSource,
    ) -> *mut ConvertWordToSmiOrDeoptOp {
        let op: *mut ConvertWordToSmiOrDeoptOp =
            FixedArityOperationT_2_ConvertWordToSmiOrDeoptOp::New_ShadowyOpIndex_d2d7(
                this, args, args_2, args_3, args_4, args_5,
            );
        Self::IncrementInputUses_ConvertWordToSmiOrDeoptOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DeadOp(this: *mut Self) -> *mut DeadOp {
        let op: *mut DeadOp = FixedArityOperationT_0_DeadOp::New(this);
        Self::IncrementInputUses_DeadOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DebugBreakOp(this: *mut Self) -> *mut DebugBreakOp {
        let op: *mut DebugBreakOp = FixedArityOperationT_0_DebugBreakOp::New(this);
        Self::IncrementInputUses_DebugBreakOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DebugPrintOp_412e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: RegisterRepresentation,
    ) -> *mut DebugPrintOp {
        let op: *mut DebugPrintOp =
            DebugPrintOp::New(this, args.base, OptionalV_String_::new_OptionalOpIndex(args_2), args_3);
        Self::IncrementInputUses_DebugPrintOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DeoptimizeIfOp_3a1b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> *mut DeoptimizeIfOp {
        let op: *mut DeoptimizeIfOp =
            FixedArityOperationT_2_DeoptimizeIfOp::New_ShadowyOpIndex_c4b2(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_DeoptimizeIfOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DeoptimizeOp_21aa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const DeoptimizeParameters,
    ) -> *mut DeoptimizeOp {
        let op: *mut DeoptimizeOp = FixedArityOperationT_1_DeoptimizeOp::New_ShadowyOpIndex_be57(this, args, args_2);
        Self::IncrementInputUses_DeoptimizeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DidntThrowOp_b9b1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *const Vector_const_RegisterRepresentation,
        args_4: OpEffects,
    ) -> *mut DidntThrowOp {
        let op: *mut DidntThrowOp =
            FixedArityOperationT_1_DidntThrowOp::New_ShadowyOpIndex_ced4(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_DidntThrowOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_DidntThrowOp_42a0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: bool,
        args_3: *mut Vector_const_RegisterRepresentation,
        args_4: OpEffects,
    ) -> *mut DidntThrowOp {
        let op: *mut DidntThrowOp =
            FixedArityOperationT_1_DidntThrowOp::New_ShadowyOpIndex_b85c(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_DidntThrowOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c478(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> *mut DoubleArrayMinMaxOp {
        let op: *mut DoubleArrayMinMaxOp =
            FixedArityOperationT_1_DoubleArrayMinMaxOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_DoubleArrayMinMaxOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4ac1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut EnsureWritableFastElementsOp {
        let op: *mut EnsureWritableFastElementsOp =
            FixedArityOperationT_2_EnsureWritableFastElementsOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_EnsureWritableFastElementsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_b718(this: *mut Self, args: ShadowyOpIndex, args_2: bool) -> *mut ExternConvertAnyOp {
        let op: *mut ExternConvertAnyOp =
            FixedArityOperationT_1_ExternConvertAnyOp::New_ShadowyOpIndex_bool(this, args, args_2);
        Self::IncrementInputUses_ExternConvertAnyOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FastApiCallOp_42aa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndexVectorWrapper,
        args_5: *const FastApiCallParameters,
        args_6: Vector_const_RegisterRepresentation,
    ) -> *mut FastApiCallOp {
        let op: *mut FastApiCallOp = FastApiCallOp::New(
            this,
            args.to_V_LazyFrameState_LazyFrameState(),
            args_2.to_V_Object_Object(),
            args_3.to_V_Context_Context(),
            args_4.to_Vector_const_OpIndex(),
            args_5,
            args_6,
        );
        Self::IncrementInputUses_FastApiCallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d572(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> *mut FindOrderedHashEntryOp {
        let op: *mut FindOrderedHashEntryOp =
            FixedArityOperationT_2_FindOrderedHashEntryOp::New_ShadowyOpIndex_7560(this, args, args_2, args_3);
        Self::IncrementInputUses_FindOrderedHashEntryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_44e2(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut Float64SameValueOp {
        let op: *mut Float64SameValueOp =
            FixedArityOperationT_2_Float64SameValueOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_Float64SameValueOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FloatBinopOp_e595(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> *mut FloatBinopOp {
        let op: *mut FloatBinopOp =
            FixedArityOperationT_2_FloatBinopOp::New_ShadowyOpIndex_989e(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_FloatBinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FloatIsOp_1fd3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> *mut FloatIsOp {
        let op: *mut FloatIsOp = FixedArityOperationT_1_FloatIsOp::New_ShadowyOpIndex_0848(this, args, args_2, args_3);
        Self::IncrementInputUses_FloatIsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FloatUnaryOp_2f8a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> *mut FloatUnaryOp {
        let op: *mut FloatUnaryOp =
            FixedArityOperationT_1_FloatUnaryOp::New_ShadowyOpIndex_536a(this, args, args_2, args_3);
        Self::IncrementInputUses_FloatUnaryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FrameConstantOp_Kind(this: *mut Self, args: FrameConstantOp_Kind) -> *mut FrameConstantOp {
        let op: *mut FrameConstantOp = FixedArityOperationT_0_FrameConstantOp::New_Kind(this, args);
        Self::IncrementInputUses_FrameConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FrameStateOp_28af(
        this: *mut Self,
        args: Vector_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        let op: *mut FrameStateOp = OperationT_FrameStateOp::New_bool_const_FrameStateData_ptr(
            this,
            ShadowyOpIndexVectorWrapper::new(args),
            args_2,
            args_3,
        );
        Self::IncrementInputUses_FrameStateOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_FrameStateOp_40c9(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> *mut FrameStateOp {
        let op: *mut FrameStateOp =
            OperationT_FrameStateOp::New_bool_const_FrameStateData_ptr(this, args, args_2, args_3);
        Self::IncrementInputUses_FrameStateOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GenericBinopOp_5b97(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: GenericBinopOp_Kind,
        args_6: LazyDeoptOnThrow,
    ) -> *mut GenericBinopOp {
        let op: *mut GenericBinopOp = FixedArityOperationT_4_GenericBinopOp::New_ShadowyOpIndex_8ce4(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::IncrementInputUses_GenericBinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GenericUnopOp_23d5(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: GenericUnopOp_Kind,
        args_5: LazyDeoptOnThrow,
    ) -> *mut GenericUnopOp {
        let op: *mut GenericUnopOp =
            FixedArityOperationT_3_GenericUnopOp::New_ShadowyOpIndex_9639(this, args, args_2, args_3, args_4, args_5);
        Self::IncrementInputUses_GenericUnopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_cb9d(this: *mut Self) -> *mut GetContinuationPreservedEmbedderDataOp {
        let op: *mut GetContinuationPreservedEmbedderDataOp = FixedArityOperationT_0_d8d6::New(this);
        Self::IncrementInputUses_5a73(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GlobalGetOp_5abd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const WasmGlobal,
    ) -> *mut GlobalGetOp {
        let op: *mut GlobalGetOp = FixedArityOperationT_1_GlobalGetOp::New_ShadowyOpIndex_294d(this, args, args_2);
        Self::IncrementInputUses_GlobalGetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GlobalSetOp_e073(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: *const WasmGlobal,
    ) -> *mut GlobalSetOp {
        let op: *mut GlobalSetOp =
            FixedArityOperationT_2_GlobalSetOp::New_ShadowyOpIndex_90a1(this, args, args_2, args_3);
        Self::IncrementInputUses_GlobalSetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_GotoOp_Block_ptr_bool(this: *mut Self, args: *mut Block, args_2: bool) -> *mut GotoOp {
        let op: *mut GotoOp = FixedArityOperationT_0_GotoOp::New_Block_ptr_bool(this, args, args_2);
        Self::IncrementInputUses_GotoOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_IsNullOp_120c(this: *mut Self, args: ShadowyOpIndex, args_2: ValueType) -> *mut IsNullOp {
        let op: *mut IsNullOp = FixedArityOperationT_1_IsNullOp::New_ShadowyOpIndex_ValueType(this, args, args_2);
        Self::IncrementInputUses_IsNullOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_IsRootConstantOp_9ff0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RootIndex,
    ) -> *mut IsRootConstantOp {
        let op: *mut IsRootConstantOp =
            FixedArityOperationT_1_IsRootConstantOp::New_ShadowyOpIndex_RootIndex(this, args, args_2);
        Self::IncrementInputUses_IsRootConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_JSStackCheckOp_42a0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOp_Kind,
    ) -> *mut JSStackCheckOp {
        let op: *mut JSStackCheckOp = JSStackCheckOp::New(
            this,
            args.to_V_Context_Context(),
            OptionalV_LazyFrameState::new_OptionalOpIndex(args_2),
            args_3,
        );
        Self::IncrementInputUses_JSStackCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_JSStackCheckOp_63cf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_LazyFrameState,
        args_3: JSStackCheckOp_Kind,
    ) -> *mut JSStackCheckOp {
        let op: *mut JSStackCheckOp = JSStackCheckOp::New(this, args.to_V_Context_Context(), args_2, args_3);
        Self::IncrementInputUses_JSStackCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_2cb3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ExternalArrayType,
    ) -> *mut LoadDataViewElementOp {
        let op: *mut LoadDataViewElementOp = FixedArityOperationT_4_LoadDataViewElementOp::New_ShadowyOpIndex_5daa(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_LoadDataViewElementOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_5ff5(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> *mut LoadDictionaryFieldOp {
        let op: *mut LoadDictionaryFieldOp = FixedArityOperationT_4_LoadDictionaryFieldOp::New_ShadowyOpIndex_8411(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9,
        );
        Self::IncrementInputUses_LoadDictionaryFieldOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_05a2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ExternalPointerTag,
    ) -> *mut LoadExternalPointerOp {
        let op: *mut LoadExternalPointerOp =
            FixedArityOperationT_1_LoadExternalPointerOp::New_ShadowyOpIndex_93fd(this, args, args_2);
        Self::IncrementInputUses_LoadExternalPointerOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_5177(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ExternalPointerTagRange,
    ) -> *mut LoadExternalPointerOp {
        let op: *mut LoadExternalPointerOp =
            FixedArityOperationT_1_LoadExternalPointerOp::New_ShadowyOpIndex_7c41(this, args, args_2);
        Self::IncrementInputUses_LoadExternalPointerOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c570(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut LoadFieldByIndexOp {
        let op: *mut LoadFieldByIndexOp =
            FixedArityOperationT_2_LoadFieldByIndexOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_LoadFieldByIndexOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadMessageOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut LoadMessageOp {
        let op: *mut LoadMessageOp = FixedArityOperationT_1_LoadMessageOp::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_LoadMessageOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadOp_4509(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> *mut LoadOp {
        let op: *mut LoadOp = LoadOp::New(this, args.base, args_2, args_3, args_4, args_5, args_6, args_7);
        Self::IncrementInputUses_LoadOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadRootRegisterOp(this: *mut Self) -> *mut LoadRootRegisterOp {
        let op: *mut LoadRootRegisterOp = FixedArityOperationT_0_LoadRootRegisterOp::New(this);
        Self::IncrementInputUses_LoadRootRegisterOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ef8c(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut LoadStackArgumentOp {
        let op: *mut LoadStackArgumentOp =
            FixedArityOperationT_2_LoadStackArgumentOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_LoadStackArgumentOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_LoadStackPointerOp(this: *mut Self) -> *mut LoadStackPointerOp {
        let op: *mut LoadStackPointerOp = FixedArityOperationT_0_LoadStackPointerOp::New(this);
        Self::IncrementInputUses_LoadStackPointerOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_0acc(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: TrustedPointerTagRange,
        args_5: i32,
    ) -> *mut LoadTrustedPointerOp {
        let op: *mut LoadTrustedPointerOp = FixedArityOperationT_2_LoadTrustedPointerOp::New_ShadowyOpIndex_99ee(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_LoadTrustedPointerOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_90ac(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ExternalArrayType,
    ) -> *mut LoadTypedElementOp {
        let op: *mut LoadTypedElementOp = FixedArityOperationT_4_LoadTypedElementOp::New_ShadowyOpIndex_9cac(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_LoadTypedElementOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MajorGCForCompilerTestingOp(this: *mut Self) -> *mut MajorGCForCompilerTestingOp {
        let op: *mut MajorGCForCompilerTestingOp = FixedArityOperationT_0_MajorGCForCompilerTestingOp::New(this);
        Self::IncrementInputUses_MajorGCForCompilerTestingOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MakeTupleOp_Vector_OpIndex(this: *mut Self, args: Vector_OpIndex) -> *mut MakeTupleOp {
        let op: *mut MakeTupleOp = OperationT_MakeTupleOp::New(this, ShadowyOpIndexVectorWrapper::new(args));
        Self::IncrementInputUses_MakeTupleOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MakeTupleOp_0bb2(this: *mut Self, args: ShadowyOpIndexVectorWrapper) -> *mut MakeTupleOp {
        let op: *mut MakeTupleOp = OperationT_MakeTupleOp::New(this, args);
        Self::IncrementInputUses_MakeTupleOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_cdaa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> *mut MaybeGrowFastElementsOp {
        let op: *mut MaybeGrowFastElementsOp = FixedArityOperationT_5_MaybeGrowFastElementsOp::New_ShadowyOpIndex_006b(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7,
        );
        Self::IncrementInputUses_MaybeGrowFastElementsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MemoryBarrierOp_7e18(this: *mut Self, args: AtomicMemoryOrder) -> *mut MemoryBarrierOp {
        let op: *mut MemoryBarrierOp = FixedArityOperationT_0_MemoryBarrierOp::New_AtomicMemoryOrder(this, args);
        Self::IncrementInputUses_MemoryBarrierOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MemoryCopyOp_85eb(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut MemoryCopyOp {
        let op: *mut MemoryCopyOp =
            FixedArityOperationT_3_MemoryCopyOp::New_ShadowyOpIndex_8906(this, args, args_2, args_3);
        Self::IncrementInputUses_MemoryCopyOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_MemoryFillOp_4fd1(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut MemoryFillOp {
        let op: *mut MemoryFillOp =
            FixedArityOperationT_3_MemoryFillOp::New_ShadowyOpIndex_b21a(this, args, args_2, args_3);
        Self::IncrementInputUses_MemoryFillOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4a1d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> *mut NewArgumentsElementsOp {
        let op: *mut NewArgumentsElementsOp =
            FixedArityOperationT_1_NewArgumentsElementsOp::New_ShadowyOpIndex_7737(this, args, args_2, args_3);
        Self::IncrementInputUses_NewArgumentsElementsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_NewArrayOp_62a0(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> *mut NewArrayOp {
        let op: *mut NewArrayOp =
            FixedArityOperationT_1_NewArrayOp::New_ShadowyOpIndex_a0b4(this, args, args_2, args_3);
        Self::IncrementInputUses_NewArrayOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_NewConsStringOp_b076(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut NewConsStringOp {
        let op: *mut NewConsStringOp =
            FixedArityOperationT_3_NewConsStringOp::New_ShadowyOpIndex_e392(this, args, args_2, args_3);
        Self::IncrementInputUses_NewConsStringOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_NullOp_ValueType(this: *mut Self, args: ValueType) -> *mut NullOp {
        let op: *mut NullOp = FixedArityOperationT_0_NullOp::New_ValueType(this, args);
        Self::IncrementInputUses_NullOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_a684(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> *mut ObjectIsNumericValueOp {
        let op: *mut ObjectIsNumericValueOp =
            FixedArityOperationT_1_ObjectIsNumericValueOp::New_ShadowyOpIndex_fdcc(this, args, args_2, args_3);
        Self::IncrementInputUses_ObjectIsNumericValueOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ObjectIsOp_e60c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> *mut ObjectIsOp {
        let op: *mut ObjectIsOp =
            FixedArityOperationT_1_ObjectIsOp::New_ShadowyOpIndex_f3c5(this, args, args_2, args_3);
        Self::IncrementInputUses_ObjectIsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_OsrValueOp_i32(this: *mut Self, args: i32) -> *mut OsrValueOp {
        let op: *mut OsrValueOp = FixedArityOperationT_0_OsrValueOp::New_i32(this, args);
        Self::IncrementInputUses_OsrValueOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_3be6(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut OverflowCheckedBinopOp {
        let op: *mut OverflowCheckedBinopOp =
            FixedArityOperationT_2_OverflowCheckedBinopOp::New_ShadowyOpIndex_e5ac(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_OverflowCheckedBinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c340(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> *mut OverflowCheckedUnaryOp {
        let op: *mut OverflowCheckedUnaryOp =
            FixedArityOperationT_1_OverflowCheckedUnaryOp::New_ShadowyOpIndex_501b(this, args, args_2, args_3);
        Self::IncrementInputUses_OverflowCheckedUnaryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ParameterOp_i32_4e11(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> *mut ParameterOp {
        let op: *mut ParameterOp = FixedArityOperationT_0_ParameterOp::New_i32_332a(this, args, args_2, args_3);
        Self::IncrementInputUses_ParameterOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PauseOp(this: *mut Self) -> *mut PauseOp {
        let op: *mut PauseOp = FixedArityOperationT_0_PauseOp::New(this);
        Self::IncrementInputUses_PauseOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PendingLoopPhiOp_6376(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
    ) -> *mut PendingLoopPhiOp {
        let op: *mut PendingLoopPhiOp =
            FixedArityOperationT_1_PendingLoopPhiOp::New_ShadowyOpIndex_b848(this, args, args_2);
        Self::IncrementInputUses_PendingLoopPhiOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PhiOp_bf7b(
        this: *mut Self,
        args: ShadowyOpIndexVectorWrapper,
        args_2: RegisterRepresentation,
    ) -> *mut PhiOp {
        let op: *mut PhiOp = OperationT_PhiOp::New_RegisterRepresentation(this, args, args_2);
        Self::IncrementInputUses_PhiOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_PrepareForLoopOp_4d56(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: FeedbackSource,
    ) -> *mut PrepareForLoopOp {
        let op: *mut PrepareForLoopOp =
            FixedArityOperationT_1_PrepareForLoopOp::New_ShadowyOpIndex_FeedbackSource(this, args, args_2);
        Self::IncrementInputUses_PrepareForLoopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e6ab(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut ProcessWasmArgumentOp {
        let op: *mut ProcessWasmArgumentOp =
            FixedArityOperationT_2_ProcessWasmArgumentOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_ProcessWasmArgumentOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ProjectionOp_dff8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> *mut ProjectionOp {
        let op: *mut ProjectionOp =
            FixedArityOperationT_1_ProjectionOp::New_ShadowyOpIndex_ec57(this, args, args_2, args_3);
        Self::IncrementInputUses_ProjectionOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RetainOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut RetainOp {
        let op: *mut RetainOp = FixedArityOperationT_1_RetainOp::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_RetainOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ReturnOp_d545(this: *mut Self, args: ShadowyOpIndex, args_2: Vector_OpIndex) -> *mut ReturnOp {
        let op: *mut ReturnOp =
            ReturnOp::New(this, args.to_V_Word32_Word32(), args_2.to_Vector_const_OpIndex_OpIndex());
        Self::IncrementInputUses_ReturnOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ReturnOp_5a5e(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
    ) -> *mut ReturnOp {
        let op: *mut ReturnOp = ReturnOp::New(this, args.to_V_Word32_Word32(), args_2.to_Vector_const_OpIndex());
        Self::IncrementInputUses_ReturnOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RootConstantOp_RootIndex(this: *mut Self, args: RootIndex) -> *mut RootConstantOp {
        let op: *mut RootConstantOp = FixedArityOperationT_0_RootConstantOp::New_RootIndex(this, args);
        Self::IncrementInputUses_RootConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RttCanonOp_27af(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ModuleTypeIndex,
    ) -> *mut RttCanonOp {
        let op: *mut RttCanonOp =
            FixedArityOperationT_1_RttCanonOp::New_ShadowyOpIndex_ModuleTypeIndex(this, args, args_2);
        Self::IncrementInputUses_RttCanonOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_RuntimeAbortOp_AbortReason(this: *mut Self, args: AbortReason) -> *mut RuntimeAbortOp {
        let op: *mut RuntimeAbortOp = FixedArityOperationT_0_RuntimeAbortOp::New_AbortReason(this, args);
        Self::IncrementInputUses_RuntimeAbortOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SameValueOp_9e01(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: SameValueOp_Mode,
    ) -> *mut SameValueOp {
        let op: *mut SameValueOp =
            FixedArityOperationT_2_SameValueOp::New_ShadowyOpIndex_8f61(this, args, args_2, args_3);
        Self::IncrementInputUses_SameValueOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SelectOp_6e79(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> *mut SelectOp {
        let op: *mut SelectOp = FixedArityOperationT_3_SelectOp::New_ShadowyOpIndex_c214(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::IncrementInputUses_SelectOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_2989(this: *mut Self, args: ShadowyOpIndex) -> *mut SetContinuationPreservedEmbedderDataOp {
        let op: *mut SetContinuationPreservedEmbedderDataOp =
            FixedArityOperationT_1_a297::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_4c61(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SetStackPointerOp_ShadowyOpIndex(
        this: *mut Self,
        args: ShadowyOpIndex,
    ) -> *mut SetStackPointerOp {
        let op: *mut SetStackPointerOp = FixedArityOperationT_1_SetStackPointerOp::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_SetStackPointerOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ShiftOp_383d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut ShiftOp {
        let op: *mut ShiftOp =
            FixedArityOperationT_2_ShiftOp::New_ShadowyOpIndex_1451(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_ShiftOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128BinopOp_4451(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128BinopOp_Kind,
    ) -> *mut Simd128BinopOp {
        let op: *mut Simd128BinopOp =
            FixedArityOperationT_2_Simd128BinopOp::New_ShadowyOpIndex_8650(this, args, args_2, args_3);
        Self::IncrementInputUses_Simd128BinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ConstantOp_const_u8_ptr(this: *mut Self, args: *const u8) -> *mut Simd128ConstantOp {
        let op: *mut Simd128ConstantOp = FixedArityOperationT_0_Simd128ConstantOp::New_const_u8_ptr(this, args);
        Self::IncrementInputUses_Simd128ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ConstantOp_array_u8_16(this: *mut Self, args: array_u8_16) -> *mut Simd128ConstantOp {
        let op: *mut Simd128ConstantOp = FixedArityOperationT_0_Simd128ConstantOp::New_array_u8_16(this, args);
        Self::IncrementInputUses_Simd128ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_07c8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> *mut Simd128ExtractLaneOp {
        let op: *mut Simd128ExtractLaneOp =
            FixedArityOperationT_1_Simd128ExtractLaneOp::New_ShadowyOpIndex_Kind_u8(this, args, args_2, args_3);
        Self::IncrementInputUses_Simd128ExtractLaneOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_4371(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Simd128LaneMemoryOp_Mode,
        args_5: LoadOp_Kind,
        args_6: Simd128LaneMemoryOp_LaneKind,
        args_7: u8,
        args_8: i32,
    ) -> *mut Simd128LaneMemoryOp {
        let op: *mut Simd128LaneMemoryOp = FixedArityOperationT_3_Simd128LaneMemoryOp::New_ShadowyOpIndex_4ac6(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8,
        );
        Self::IncrementInputUses_Simd128LaneMemoryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_405a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadPairDeinterleaveOp_Kind,
    ) -> *mut Simd128LoadPairDeinterleaveOp {
        let op: *mut Simd128LoadPairDeinterleaveOp =
            FixedArityOperationT_2_Simd128LoadPairDeinterleaveOp::New_ShadowyOpIndex_6175(
                this, args, args_2, args_3, args_4,
            );
        Self::IncrementInputUses_Simd128LoadPairDeinterleaveOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_6178(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd128LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> *mut Simd128LoadTransformOp {
        let op: *mut Simd128LoadTransformOp = FixedArityOperationT_2_Simd128LoadTransformOp::New_ShadowyOpIndex_efd3(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_Simd128LoadTransformOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_87a9(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
        args_5: u8,
    ) -> *mut Simd128MoveLaneOp {
        let op: *mut Simd128MoveLaneOp = FixedArityOperationT_2_Simd128MoveLaneOp::New_ShadowyOpIndex_12ec(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_Simd128MoveLaneOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ReduceOp_193c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128ReduceOp_Kind,
    ) -> *mut Simd128ReduceOp {
        let op: *mut Simd128ReduceOp =
            FixedArityOperationT_1_Simd128ReduceOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_Simd128ReduceOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d2ce(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> *mut Simd128ReplaceLaneOp {
        let op: *mut Simd128ReplaceLaneOp =
            FixedArityOperationT_2_Simd128ReplaceLaneOp::New_ShadowyOpIndex_6730(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_Simd128ReplaceLaneOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ShiftOp_0baf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShiftOp_Kind,
    ) -> *mut Simd128ShiftOp {
        let op: *mut Simd128ShiftOp =
            FixedArityOperationT_2_Simd128ShiftOp::New_ShadowyOpIndex_dbe8(this, args, args_2, args_3);
        Self::IncrementInputUses_Simd128ShiftOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ShuffleOp_0045(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShuffleOp_Kind,
        args_4: *const u8,
    ) -> *mut Simd128ShuffleOp {
        let op: *mut Simd128ShuffleOp =
            FixedArityOperationT_2_Simd128ShuffleOp::New_ShadowyOpIndex_4daa(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_Simd128ShuffleOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128ShuffleOp_8c18(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd128ShuffleOp_Kind,
        args_4: array_u8_16,
    ) -> *mut Simd128ShuffleOp {
        let op: *mut Simd128ShuffleOp =
            FixedArityOperationT_2_Simd128ShuffleOp::New_ShadowyOpIndex_b7ba(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_Simd128ShuffleOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128SplatOp_d50c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128SplatOp_Kind,
    ) -> *mut Simd128SplatOp {
        let op: *mut Simd128SplatOp =
            FixedArityOperationT_1_Simd128SplatOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_Simd128SplatOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128TernaryOp_5213(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Simd128TernaryOp_Kind,
    ) -> *mut Simd128TernaryOp {
        let op: *mut Simd128TernaryOp =
            FixedArityOperationT_3_Simd128TernaryOp::New_ShadowyOpIndex_a4aa(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_Simd128TernaryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128TestOp_977d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128TestOp_Kind,
    ) -> *mut Simd128TestOp {
        let op: *mut Simd128TestOp = FixedArityOperationT_1_Simd128TestOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_Simd128TestOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd128UnaryOp_3a5c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd128UnaryOp_Kind,
    ) -> *mut Simd128UnaryOp {
        let op: *mut Simd128UnaryOp =
            FixedArityOperationT_1_Simd128UnaryOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_Simd128UnaryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256BinopOp_544d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256BinopOp_Kind,
    ) -> *mut Simd256BinopOp {
        let op: *mut Simd256BinopOp =
            FixedArityOperationT_2_Simd256BinopOp::New_ShadowyOpIndex_76a2(this, args, args_2, args_3);
        Self::IncrementInputUses_Simd256BinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ConstantOp_const_u8_ptr(this: *mut Self, args: *const u8) -> *mut Simd256ConstantOp {
        let op: *mut Simd256ConstantOp = FixedArityOperationT_0_Simd256ConstantOp::New_const_u8_ptr(this, args);
        Self::IncrementInputUses_Simd256ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ConstantOp_array_u8_32(this: *mut Self, args: array_u8_32) -> *mut Simd256ConstantOp {
        let op: *mut Simd256ConstantOp = FixedArityOperationT_0_Simd256ConstantOp::New_array_u8_32(this, args);
        Self::IncrementInputUses_Simd256ConstantOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e54c(this: *mut Self, args: ShadowyOpIndex, args_2: u8) -> *mut Simd256Extract128LaneOp {
        let op: *mut Simd256Extract128LaneOp =
            FixedArityOperationT_1_Simd256Extract128LaneOp::New_ShadowyOpIndex_u8(this, args, args_2);
        Self::IncrementInputUses_Simd256Extract128LaneOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d6e7(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: LoadOp_Kind,
        args_4: Simd256LoadTransformOp_TransformKind,
        args_5: i32,
    ) -> *mut Simd256LoadTransformOp {
        let op: *mut Simd256LoadTransformOp = FixedArityOperationT_2_Simd256LoadTransformOp::New_ShadowyOpIndex_b14e(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_Simd256LoadTransformOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ShiftOp_d645(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256ShiftOp_Kind,
    ) -> *mut Simd256ShiftOp {
        let op: *mut Simd256ShiftOp =
            FixedArityOperationT_2_Simd256ShiftOp::New_ShadowyOpIndex_710b(this, args, args_2, args_3);
        Self::IncrementInputUses_Simd256ShiftOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ShufdOp_ShadowyOpIndex_u8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u8,
    ) -> *mut Simd256ShufdOp {
        let op: *mut Simd256ShufdOp = FixedArityOperationT_1_Simd256ShufdOp::New_ShadowyOpIndex_u8(this, args, args_2);
        Self::IncrementInputUses_Simd256ShufdOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256ShufpsOp_ab3c(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: u8,
    ) -> *mut Simd256ShufpsOp {
        let op: *mut Simd256ShufpsOp =
            FixedArityOperationT_2_Simd256ShufpsOp::New_ShadowyOpIndex_ShadowyOpIndex_u8(this, args, args_2, args_3);
        Self::IncrementInputUses_Simd256ShufpsOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256SplatOp_e3e2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd256SplatOp_Kind,
    ) -> *mut Simd256SplatOp {
        let op: *mut Simd256SplatOp =
            FixedArityOperationT_1_Simd256SplatOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_Simd256SplatOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256TernaryOp_2912(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Simd256TernaryOp_Kind,
    ) -> *mut Simd256TernaryOp {
        let op: *mut Simd256TernaryOp =
            FixedArityOperationT_3_Simd256TernaryOp::New_ShadowyOpIndex_927d(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_Simd256TernaryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256UnaryOp_85dd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Simd256UnaryOp_Kind,
    ) -> *mut Simd256UnaryOp {
        let op: *mut Simd256UnaryOp =
            FixedArityOperationT_1_Simd256UnaryOp::New_ShadowyOpIndex_Kind(this, args, args_2);
        Self::IncrementInputUses_Simd256UnaryOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Simd256UnpackOp_4ab8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Simd256UnpackOp_Kind,
    ) -> *mut Simd256UnpackOp {
        let op: *mut Simd256UnpackOp =
            FixedArityOperationT_2_Simd256UnpackOp::New_ShadowyOpIndex_5bf7(this, args, args_2, args_3);
        Self::IncrementInputUses_Simd256UnpackOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_007d(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut SimdPack128To256Op {
        let op: *mut SimdPack128To256Op =
            FixedArityOperationT_2_SimdPack128To256Op::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_SimdPack128To256Op(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_a8e6(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: StackCheckKind,
    ) -> *mut StackPointerGreaterThanOp {
        let op: *mut StackPointerGreaterThanOp =
            FixedArityOperationT_1_StackPointerGreaterThanOp::New_ShadowyOpIndex_StackCheckKind(this, args, args_2);
        Self::IncrementInputUses_StackPointerGreaterThanOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StackSlotOp_i32_i32_bool(
        this: *mut Self,
        args: i32,
        args_2: i32,
        args_3: bool,
    ) -> *mut StackSlotOp {
        let op: *mut StackSlotOp = FixedArityOperationT_0_StackSlotOp::New_i32_i32_bool(this, args, args_2, args_3);
        Self::IncrementInputUses_StackSlotOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StaticAssertOp_b4ef(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const i8,
    ) -> *mut StaticAssertOp {
        let op: *mut StaticAssertOp =
            FixedArityOperationT_1_StaticAssertOp::New_ShadowyOpIndex_const_i8_ptr(this, args, args_2);
        Self::IncrementInputUses_StaticAssertOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_dd9a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ExternalArrayType,
    ) -> *mut StoreDataViewElementOp {
        let op: *mut StoreDataViewElementOp = FixedArityOperationT_5_StoreDataViewElementOp::New_ShadowyOpIndex_947e(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::IncrementInputUses_StoreDataViewElementOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StoreMessageOp_0cdf(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut StoreMessageOp {
        let op: *mut StoreMessageOp =
            FixedArityOperationT_2_StoreMessageOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_StoreMessageOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StoreOp_8b5d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: ShadowyOpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_AtomicMemoryOrder,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> *mut StoreOp {
        let op: *mut StoreOp = StoreOp::New(
            this,
            args.base,
            args_2,
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
        );
        Self::IncrementInputUses_StoreOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_09a4(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ExternalArrayType,
    ) -> *mut StoreTypedElementOp {
        let op: *mut StoreTypedElementOp = FixedArityOperationT_5_StoreTypedElementOp::New_ShadowyOpIndex_aa56(
            this, args, args_2, args_3, args_4, args_5, args_6,
        );
        Self::IncrementInputUses_StoreTypedElementOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringAsWtf16Op_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut StringAsWtf16Op {
        let op: *mut StringAsWtf16Op = FixedArityOperationT_1_StringAsWtf16Op::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_StringAsWtf16Op(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringAtOp_7c18(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: StringAtOp_Kind,
    ) -> *mut StringAtOp {
        let op: *mut StringAtOp =
            FixedArityOperationT_2_StringAtOp::New_ShadowyOpIndex_b462(this, args, args_2, args_3);
        Self::IncrementInputUses_StringAtOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_d417(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: StringComparisonOp_Kind,
    ) -> *mut StringComparisonOp {
        let op: *mut StringComparisonOp =
            FixedArityOperationT_2_StringComparisonOp::New_ShadowyOpIndex_1b05(this, args, args_2, args_3);
        Self::IncrementInputUses_StringComparisonOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringConcatOp_0dd9(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringConcatOp {
        let op: *mut StringConcatOp =
            FixedArityOperationT_3_StringConcatOp::New_ShadowyOpIndex_fb18(this, args, args_2, args_3);
        Self::IncrementInputUses_StringConcatOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_fc38(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut StringFromCodePointAtOp {
        let op: *mut StringFromCodePointAtOp =
            FixedArityOperationT_2_StringFromCodePointAtOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_StringFromCodePointAtOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringIndexOfOp_9e53(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringIndexOfOp {
        let op: *mut StringIndexOfOp =
            FixedArityOperationT_3_StringIndexOfOp::New_ShadowyOpIndex_3fd6(this, args, args_2, args_3);
        Self::IncrementInputUses_StringIndexOfOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringLengthOp_ShadowyOpIndex(this: *mut Self, args: ShadowyOpIndex) -> *mut StringLengthOp {
        let op: *mut StringLengthOp = FixedArityOperationT_1_StringLengthOp::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_StringLengthOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e44b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: ShadowyOpIndex,
        args_6: ShadowyOpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> *mut StringLocaleCompareIntlOp {
        let op: *mut StringLocaleCompareIntlOp =
            FixedArityOperationT_6_StringLocaleCompareIntlOp::New_ShadowyOpIndex_b188(
                this, args, args_2, args_3, args_4, args_5, args_6, args_7,
            );
        Self::IncrementInputUses_StringLocaleCompareIntlOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_f5dd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
    ) -> *mut StringOrOddballStrictEqualOp {
        let op: *mut StringOrOddballStrictEqualOp =
            FixedArityOperationT_2_StringOrOddballStrictEqualOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_StringOrOddballStrictEqualOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_113e(this: *mut Self, args: ShadowyOpIndex) -> *mut StringPrepareForGetCodeUnitOp {
        let op: *mut StringPrepareForGetCodeUnitOp =
            FixedArityOperationT_1_StringPrepareForGetCodeUnitOp::New_ShadowyOpIndex(this, args);
        Self::IncrementInputUses_StringPrepareForGetCodeUnitOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StringSliceOp_3045(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringSliceOp {
        let op: *mut StringSliceOp =
            FixedArityOperationT_3_StringSliceOp::New_ShadowyOpIndex_91d5(this, args, args_2, args_3);
        Self::IncrementInputUses_StringSliceOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_6681(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut StringSubstringOp {
        let op: *mut StringSubstringOp =
            FixedArityOperationT_3_StringSubstringOp::New_ShadowyOpIndex_7046(this, args, args_2, args_3);
        Self::IncrementInputUses_StringSubstringOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_a416(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: StringToCaseIntlOp_Kind,
        args_5: LazyDeoptOnThrow,
    ) -> *mut StringToCaseIntlOp {
        let op: *mut StringToCaseIntlOp = FixedArityOperationT_3_StringToCaseIntlOp::New_ShadowyOpIndex_231a(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_StringToCaseIntlOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_52ad(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: AtomicRMWOp_BinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        let op: *mut StructAtomicRMWOp = StructAtomicRMWOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_StructAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_78ca(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV_Any,
        args_4: AtomicRMWOp_BinOp,
        args_5: *const StructType,
        args_6: ModuleTypeIndex,
        args_7: i32,
        args_8: CheckForNull,
        args_9: AtomicMemoryOrder,
    ) -> *mut StructAtomicRMWOp {
        let op: *mut StructAtomicRMWOp = StructAtomicRMWOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            args_3.base,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
        );
        Self::IncrementInputUses_StructAtomicRMWOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructGetOp_075d(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional_AtomicMemoryOrder,
    ) -> *mut StructGetOp {
        let op: *mut StructGetOp = StructGetOp::New(
            this,
            args.to_V_bf85_d0e5(),
            OptionalV_EagerFrameState::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        Self::IncrementInputUses_StructGetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructGetOp_691b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_EagerFrameState,
        args_3: *const StructType,
        args_4: ModuleTypeIndex,
        args_5: i32,
        args_6: bool,
        args_7: CheckForNull,
        args_8: optional_AtomicMemoryOrder,
    ) -> *mut StructGetOp {
        let op: *mut StructGetOp =
            StructGetOp::New(this, args.to_V_bf85_d0e5(), args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        Self::IncrementInputUses_StructGetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructSetOp_95fa(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalOpIndex,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional_AtomicMemoryOrder,
        args_9: WriteBarrierKind,
        args_10: StructSetOp_Kind,
    ) -> *mut StructSetOp {
        let op: *mut StructSetOp = StructSetOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            OptionalV_EagerFrameState::new_OptionalOpIndex(args_3),
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        Self::IncrementInputUses_StructSetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_StructSetOp_e228(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: OptionalV_EagerFrameState,
        args_4: *const StructType,
        args_5: ModuleTypeIndex,
        args_6: i32,
        args_7: CheckForNull,
        args_8: optional_AtomicMemoryOrder,
        args_9: WriteBarrierKind,
        args_10: StructSetOp_Kind,
    ) -> *mut StructSetOp {
        let op: *mut StructSetOp = StructSetOp::New(
            this,
            args.to_V_bf85_d0e5(),
            args_2.to_V_Any_Any(),
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        );
        Self::IncrementInputUses_StructSetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_SwitchOp_00db(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Vector_Case,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> *mut SwitchOp {
        let op: *mut SwitchOp =
            FixedArityOperationT_1_SwitchOp::New_ShadowyOpIndex_0140(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_SwitchOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TaggedBitcastOp_7361(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> *mut TaggedBitcastOp {
        let op: *mut TaggedBitcastOp =
            FixedArityOperationT_1_TaggedBitcastOp::New_ShadowyOpIndex_2c4d(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_TaggedBitcastOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TailCallOp_eb45(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: Vector_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        let op: *mut TailCallOp = TailCallOp::New(this, args.base, args_2.to_Vector_const_OpIndex_OpIndex(), args_3);
        Self::IncrementInputUses_TailCallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TailCallOp_3127(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndexVectorWrapper,
        args_3: *const TSCallDescriptor,
    ) -> *mut TailCallOp {
        let op: *mut TailCallOp = TailCallOp::New(this, args.base, args_2.to_Vector_const_OpIndex(), args_3);
        Self::IncrementInputUses_TailCallOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c6ee(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: Object_Conversion,
        args_5: LazyDeoptOnThrow,
    ) -> *mut ToNumberOrNumericOp {
        let op: *mut ToNumberOrNumericOp = FixedArityOperationT_3_ToNumberOrNumericOp::New_ShadowyOpIndex_2b65(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_ToNumberOrNumericOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_b1fd(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: TransitionAndStoreArrayElementOp_Kind,
        args_5: MaybeHandle_Map,
        args_6: MaybeHandle_Map,
    ) -> *mut TransitionAndStoreArrayElementOp {
        let op: *mut TransitionAndStoreArrayElementOp =
            FixedArityOperationT_3_62d3::New_ShadowyOpIndex_4c3a(this, args, args_2, args_3, args_4, args_5, args_6);
        Self::IncrementInputUses_TransitionAndStoreArrayElementOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_cb92(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ElementsTransition,
    ) -> *mut TransitionElementsKindOp {
        let op: *mut TransitionElementsKindOp =
            FixedArityOperationT_1_TransitionElementsKindOp::New_ShadowyOpIndex_fb19(this, args, args_2);
        Self::IncrementInputUses_TransitionElementsKindOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_90d8(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> *mut TransitionElementsKindOrCheckMapOp {
        let op: *mut TransitionElementsKindOrCheckMapOp =
            FixedArityOperationT_3_e1e1::New_ShadowyOpIndex_1f25(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_ef69(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TrapIfOp_70d2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        let op: *mut TrapIfOp = TrapIfOp::New(
            this,
            args.to_V_Word32_Word32(),
            OptionalV_EagerFrameState::new_OptionalOpIndex(args_2),
            args_3,
            args_4,
        );
        Self::IncrementInputUses_TrapIfOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TrapIfOp_8742(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_EagerFrameState,
        args_3: bool,
        args_4: TrapId,
    ) -> *mut TrapIfOp {
        let op: *mut TrapIfOp = TrapIfOp::New(this, args.to_V_Word32_Word32(), args_2, args_3, args_4);
        Self::IncrementInputUses_TrapIfOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_e9d2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> *mut TruncateJSPrimitiveToUntaggedOp {
        let op: *mut TruncateJSPrimitiveToUntaggedOp =
            FixedArityOperationT_1_3461::New_ShadowyOpIndex_9fd6(this, args, args_2, args_3);
        Self::IncrementInputUses_TruncateJSPrimitiveToUntaggedOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_ac11(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> *mut TruncateJSPrimitiveToWord32OrDeoptOp {
        let op: *mut TruncateJSPrimitiveToWord32OrDeoptOp =
            FixedArityOperationT_2_c8bc::New_ShadowyOpIndex_e0a1(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_cf60(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_TryChangeOp_9aa2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: TryChangeOp_Kind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> *mut TryChangeOp {
        let op: *mut TryChangeOp =
            FixedArityOperationT_1_TryChangeOp::New_ShadowyOpIndex_98f8(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_TryChangeOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_5656(this: *mut Self, args: ShadowyOpIndex, args_2: ElementsKind) -> *mut TypedArrayLengthOp {
        let op: *mut TypedArrayLengthOp =
            FixedArityOperationT_1_TypedArrayLengthOp::New_ShadowyOpIndex_ElementsKind(this, args, args_2);
        Self::IncrementInputUses_TypedArrayLengthOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_UnreachableOp(this: *mut Self) -> *mut UnreachableOp {
        let op: *mut UnreachableOp = FixedArityOperationT_0_UnreachableOp::New(this);
        Self::IncrementInputUses_UnreachableOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_9f05(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: *const ArrayType,
    ) -> *mut WasmAllocateArrayOp {
        let op: *mut WasmAllocateArrayOp =
            FixedArityOperationT_2_WasmAllocateArrayOp::New_ShadowyOpIndex_3458(this, args, args_2, args_3);
        Self::IncrementInputUses_WasmAllocateArrayOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_7ce3(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: *const StructType,
        args_3: ModuleTypeIndex,
    ) -> *mut WasmAllocateStructOp {
        let op: *mut WasmAllocateStructOp =
            FixedArityOperationT_1_WasmAllocateStructOp::New_ShadowyOpIndex_41b1(this, args, args_2, args_3);
        Self::IncrementInputUses_WasmAllocateStructOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmFXArgBufferOp(this: *mut Self) -> *mut WasmFXArgBufferOp {
        let op: *mut WasmFXArgBufferOp = FixedArityOperationT_0_WasmFXArgBufferOp::New(this);
        Self::IncrementInputUses_WasmFXArgBufferOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmIncCoverageCounterOp_usize(this: *mut Self, args: usize) -> *mut WasmIncCoverageCounterOp {
        let op: *mut WasmIncCoverageCounterOp = FixedArityOperationT_0_WasmIncCoverageCounterOp::New_usize(this, args);
        Self::IncrementInputUses_WasmIncCoverageCounterOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmRefFuncOp_ShadowyOpIndex_u32(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: u32,
    ) -> *mut WasmRefFuncOp {
        let op: *mut WasmRefFuncOp = FixedArityOperationT_1_WasmRefFuncOp::New_ShadowyOpIndex_u32(this, args, args_2);
        Self::IncrementInputUses_WasmRefFuncOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmStackCheckOp_Kind(this: *mut Self, args: JSStackCheckOp_Kind) -> *mut WasmStackCheckOp {
        let op: *mut WasmStackCheckOp = FixedArityOperationT_0_WasmStackCheckOp::New_Kind(this, args);
        Self::IncrementInputUses_WasmStackCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTrapOp_d23c(this: *mut Self, args: OptionalOpIndex, args_2: TrapId) -> *mut WasmTrapOp {
        let op: *mut WasmTrapOp = WasmTrapOp::New(this, OptionalV_EagerFrameState::new_OptionalOpIndex(args), args_2);
        Self::IncrementInputUses_WasmTrapOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTrapOp_a319(
        this: *mut Self,
        args: OptionalV_EagerFrameState,
        args_2: TrapId,
    ) -> *mut WasmTrapOp {
        let op: *mut WasmTrapOp = WasmTrapOp::New(this, args, args_2);
        Self::IncrementInputUses_WasmTrapOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_c2f8(this: *mut Self, args: ShadowyOpIndex, args_2: ValueType) -> *mut WasmTypeAnnotationOp {
        let op: *mut WasmTypeAnnotationOp =
            FixedArityOperationT_1_WasmTypeAnnotationOp::New_ShadowyOpIndex_ValueType(this, args, args_2);
        Self::IncrementInputUses_WasmTypeAnnotationOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCastOp_53da(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCastOp {
        let op: *mut WasmTypeCastOp = WasmTypeCastOp::New(
            this,
            args.to_V_Object_Object(),
            OptionalV_Map::new_OptionalOpIndex(args_2),
            OptionalV_EagerFrameState::new_OptionalOpIndex(args_3),
            args_4,
        );
        Self::IncrementInputUses_WasmTypeCastOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCastOp_385a(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_Map,
        args_3: OptionalV_EagerFrameState,
        args_4: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCastOp {
        let op: *mut WasmTypeCastOp = WasmTypeCastOp::New(this, args.to_V_Object_Object(), args_2, args_3, args_4);
        Self::IncrementInputUses_WasmTypeCastOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCheckOp_ffe4(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalOpIndex,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        let op: *mut WasmTypeCheckOp =
            WasmTypeCheckOp::New(this, args.to_V_Object_Object(), OptionalV_Map::new_OptionalOpIndex(args_2), args_3);
        Self::IncrementInputUses_WasmTypeCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WasmTypeCheckOp_521f(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: OptionalV_Map,
        args_3: WasmTypeCheckConfig,
    ) -> *mut WasmTypeCheckOp {
        let op: *mut WasmTypeCheckOp = WasmTypeCheckOp::New(this, args.to_V_Object_Object(), args_2, args_3);
        Self::IncrementInputUses_WasmTypeCheckOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_01f1(this: *mut Self, args: ShadowyOpIndex, args_2: ShadowyOpIndex) -> *mut WeakCollectionGetOp {
        let op: *mut WeakCollectionGetOp =
            FixedArityOperationT_2_WeakCollectionGetOp::New_ShadowyOpIndex_ShadowyOpIndex(this, args, args_2);
        Self::IncrementInputUses_WeakCollectionGetOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_9845(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Word32PairBinopOp_Kind,
    ) -> *mut Word32PairBinopOp {
        let op: *mut Word32PairBinopOp = FixedArityOperationT_4_Word32PairBinopOp::New_ShadowyOpIndex_7c6d(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_Word32PairBinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Word64Add3Op_7de5(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
    ) -> *mut Word64Add3Op {
        let op: *mut Word64Add3Op =
            FixedArityOperationT_3_Word64Add3Op::New_ShadowyOpIndex_1931(this, args, args_2, args_3);
        Self::IncrementInputUses_Word64Add3Op(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_752b(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: ShadowyOpIndex,
        args_5: Word64AddSub128BinopOp_Kind,
    ) -> *mut Word64AddSub128BinopOp {
        let op: *mut Word64AddSub128BinopOp = FixedArityOperationT_4_Word64AddSub128BinopOp::New_ShadowyOpIndex_a248(
            this, args, args_2, args_3, args_4, args_5,
        );
        Self::IncrementInputUses_Word64AddSub128BinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_Word64MulWideOp_c051(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: Word64MulWideOp_Kind,
    ) -> *mut Word64MulWideOp {
        let op: *mut Word64MulWideOp =
            FixedArityOperationT_2_Word64MulWideOp::New_ShadowyOpIndex_50d5(this, args, args_2, args_3);
        Self::IncrementInputUses_Word64MulWideOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_efde(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: ShadowyOpIndex,
        args_4: WordBinopDeoptOnOverflowOp_Kind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> *mut WordBinopDeoptOnOverflowOp {
        let op: *mut WordBinopDeoptOnOverflowOp =
            FixedArityOperationT_3_WordBinopDeoptOnOverflowOp::New_ShadowyOpIndex_0c42(
                this, args, args_2, args_3, args_4, args_5, args_6, args_7,
            );
        Self::IncrementInputUses_WordBinopDeoptOnOverflowOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WordBinopOp_8ab2(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: ShadowyOpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> *mut WordBinopOp {
        let op: *mut WordBinopOp =
            FixedArityOperationT_2_WordBinopOp::New_ShadowyOpIndex_3676(this, args, args_2, args_3, args_4);
        Self::IncrementInputUses_WordBinopOp(this, op);
        op
    }

    #[inline(always)]
    pub unsafe fn Add_WordUnaryOp_34fc(
        this: *mut Self,
        args: ShadowyOpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> *mut WordUnaryOp {
        let op: *mut WordUnaryOp =
            FixedArityOperationT_1_WordUnaryOp::New_ShadowyOpIndex_24ca(this, args, args_2, args_3);
        Self::IncrementInputUses_WordUnaryOp(this, op);
        op
    }

    #[inline]
    pub unsafe fn Replace_DeadOp(this: *mut Self, replaced: OpIndex) {
        let old_op: *const Operation = Self::Get(this, replaced);
        Self::DecrementInputUses(this, old_op);
        let mut new_op = std::ptr::null_mut::<DeadOp>();
        {
            let _replace_scope = rt::scoped(OperationBuffer_ReplaceScope::new(&raw mut (*this).operations_, replaced));
            new_op = FixedArityOperationT_0_DeadOp::New(this);
        }
        Self::IncrementInputUses_DeadOp(this, new_op);
    }

    #[inline]
    pub unsafe fn Replace_GotoOp_Block_ptr_bool(this: *mut Self, replaced: OpIndex, args: *mut Block, args_3: bool) {
        let old_op: *const Operation = Self::Get(this, replaced);
        Self::DecrementInputUses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let mut new_op = std::ptr::null_mut::<GotoOp>();
        {
            let _replace_scope = rt::scoped(OperationBuffer_ReplaceScope::new(&raw mut (*this).operations_, replaced));
            new_op = FixedArityOperationT_0_GotoOp::New_Block_ptr_bool(this, args, args_3);
        }
        (*new_op).base.base.base.saturated_use_count = old_uses;
        Self::IncrementInputUses_GotoOp(this, new_op);
    }

    #[inline]
    pub unsafe fn Replace_PhiOp_9800(
        this: *mut Self,
        replaced: OpIndex,
        args: Vector_const_OpIndex,
        args_3: RegisterRepresentation,
    ) {
        let old_op: *const Operation = Self::Get(this, replaced);
        Self::DecrementInputUses(this, old_op);
        let old_uses = (*old_op).saturated_use_count;
        let mut new_op = std::ptr::null_mut::<PhiOp>();
        {
            let _replace_scope = rt::scoped(OperationBuffer_ReplaceScope::new(&raw mut (*this).operations_, replaced));
            new_op = OperationT_PhiOp::New_RegisterRepresentation(
                this,
                ShadowyOpIndexVectorWrapper::new_Vector_const_OpIndex(args),
                args_3,
            );
        }
        (*new_op).base.base.saturated_use_count = old_uses;
        Self::IncrementInputUses_PhiOp(this, new_op);
    }

    #[inline(always)]
    pub unsafe fn NewLoopHeader(this: *mut Self, origin: *const Block) -> *mut Block {
        Self::NewBlock_Kind(this, block_kind::kLoopHeader, origin)
    }

    #[inline(always)]
    pub unsafe fn NewBlock(this: *mut Self, origin: *const Block) -> *mut Block {
        Self::NewBlock_Kind(this, block_kind::kMerge, origin)
    }

    #[inline(always)]
    pub unsafe fn NewBlockUnchecked(this: *mut Self, kind: Block_Kind, origin: *const Block) -> *mut Block {
        let v_1 = (*this).next_block_;
        (*this).next_block_ = v_1.wrapping_add(1);
        let result = *(*this).all_blocks_.op_index(v_1);
        rt::new_at(result, Block::new(kind));
        if !origin.is_null() {
            Block::set_pgo_execution_count(result, Block::pgo_execution_count(origin));
        }
        Block::SetOrigin(result, origin);
        result
    }

    #[inline(always)]
    pub unsafe fn NewBlock_Kind(this: *mut Self, kind: Block_Kind, origin: *const Block) -> *mut Block {
        if (*this).next_block_ == (*this).all_blocks_.size() {
            return Self::GrowAndNewBlock(this, kind, origin);
        }
        Self::NewBlockUnchecked(this, kind, origin)
    }

    #[inline(always)]
    pub unsafe fn Add(this: *mut Self, block: *mut Block) -> bool {
        if !ZoneVector_Block_ptr::empty(&raw const (*this).bound_blocks_) && !Block::HasPredecessors(block) {
            return false;
        }
        (*block).begin_ = Self::next_operation_index(this);
        (*block).index_ = Self::next_block_index(this);
        ZoneVector_Block_ptr::push_back(&raw mut (*this).bound_blocks_, &raw const block);
        let depth = Block::ComputeDominator(block);
        (*this).dominator_tree_depth_ = (*this).dominator_tree_depth_.max(depth);
        (*this).max_merge_pred_count_ = (*this).max_merge_pred_count_.max(Block::PredecessorCount(block) as u32);
        true
    }

    #[inline]
    pub unsafe fn Finalize(this: *mut Self, block: *mut Block) {
        (*block).end_ = Self::next_operation_index(this);
        // Upading mapping from Operations to Blocks for the Operations in {block}.
        let range_1 = Self::operations(this, block);
        let mut begin_1 = iterator_range_2d0e::begin(&raw const range_1);
        let end_1 = iterator_range_2d0e::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_Operation_Graph::op_deref(&raw mut begin_1);
            Self::SetBlockOf(this, Block::index(block), Self::Index(this, op));
            Graph_OperationIterator_Operation_Graph::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn TurnLoopIntoMerge(this: *mut Self, loop_: *mut Block) {
        (*loop_).kind_ = block_kind::kMerge;
        let range_1 = Self::operations(this, loop_);
        let mut begin_1 = iterator_range_2d0e::begin(&raw const range_1);
        let end_1 = iterator_range_2d0e::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *mut Operation = Graph_OperationIterator_Operation_Graph::op_deref(&raw mut begin_1);
            let pending_phi = Operation::TryCast_PendingLoopPhiOp(op);
            if !pending_phi.is_null() {
                Self::Replace_PhiOp_9800(
                    this,
                    Self::Index(this, &raw const (*pending_phi).base.base.base),
                    VectorOf_OpIndex(initializer_list_OpIndex {
                        __begin_: &[PendingLoopPhiOp::first(pending_phi)] as *const [OpIndex; 1] as *const OpIndex,
                        __size_: 1,
                    }),
                    (*pending_phi).rep,
                );
            }
            Graph_OperationIterator_Operation_Graph::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn next_operation_index(this: *const Self) -> OpIndex { Self::EndIndex(this) }

    #[inline]
    pub unsafe fn next_block_index(this: *const Self) -> BlockIndex {
        BlockIndex::new_u32(ZoneVector_Block_ptr::size(&raw const (*this).bound_blocks_) as u32)
    }

    #[inline]
    pub unsafe fn graph_zone(this: *const Self) -> *mut Zone { (*this).graph_zone_ }

    #[inline]
    pub unsafe fn block_count(this: *const Self) -> u32 {
        ZoneVector_Block_ptr::size(&raw const (*this).bound_blocks_) as u32
    }

    #[inline]
    pub unsafe fn op_id_count(this: *const Self) -> u32 {
        ((OperationBuffer::size(&raw const (*this).operations_) as usize).wrapping_add(kSlotsPerId - 1) / kSlotsPerId)
            as u32
    }

    #[inline]
    pub unsafe fn NumberOfOperationsForDebugging(this: *const Self) -> u32 {
        let mut number_of_operations: u32 = 0;
        let range_1 = Self::AllOperations_const(this);
        let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
        let end_1 = iterator_range_b68d::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            number_of_operations = number_of_operations.wrapping_add(1);
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
        }
        number_of_operations
    }

    #[inline]
    pub unsafe fn op_id_capacity(this: *const Self) -> u32 {
        (OperationBuffer::capacity(&raw const (*this).operations_) as usize / kSlotsPerId) as u32
    }

    #[inline]
    pub unsafe fn BeginIndex(this: *const Self) -> OpIndex {
        let begin = OperationBuffer::BeginIndex(&raw const (*this).operations_);
        begin
    }

    #[inline]
    pub unsafe fn EndIndex(this: *const Self) -> OpIndex {
        let end = OperationBuffer::EndIndex(&raw const (*this).operations_);
        end
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_OpIndexIterator {
    pub index_: OpIndex,
    pub graph_: *const Graph,
}

impl Graph_OpIndexIterator {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: *const Graph) -> Self { Self { index_: index, graph_: graph } }

    #[inline]
    pub unsafe fn op_deref(self) -> OpIndex { self.index_ }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::NextIndex((*this).graph_, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::PreviousIndex((*this).graph_, (*this).index_);
        this
    }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_.op_ne(other.index_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_OperationIterator_const_Operation_const_Graph {
    pub index_: OpIndex,
    pub graph_: *const Graph,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Graph_OperationIterator_Operation_Graph {
    pub index_: OpIndex,
    pub graph_: *mut Graph,
}

impl Graph_OperationIterator_const_Operation_const_Graph {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: *const Graph) -> Self { Self { index_: index, graph_: graph } }
}

impl Graph_OperationIterator_Operation_Graph {
    #[inline]
    pub unsafe fn new(index: OpIndex, graph: *mut Graph) -> Self { Self { index_: index, graph_: graph } }
}

impl Graph_OperationIterator_const_Operation_const_Graph {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *const Operation { Graph::Get_const((*this).graph_, (*this).index_) }
}

impl Graph_OperationIterator_Operation_Graph {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Operation { Graph::Get((*this).graph_, (*this).index_) }

    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Operation { Graph::Get((*this).graph_, (*this).index_) }
}

impl Graph_OperationIterator_const_Operation_const_Graph {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::NextIndex((*this).graph_, (*this).index_);
        this
    }
}

impl Graph_OperationIterator_Operation_Graph {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::NextIndex((*this).graph_, (*this).index_);
        this
    }
}

impl Graph_OperationIterator_const_Operation_const_Graph {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::PreviousIndex((*this).graph_, (*this).index_);
        this
    }
}

impl Graph_OperationIterator_Operation_Graph {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).index_ = Graph::PreviousIndex((*this).graph_, (*this).index_);
        this
    }
}

impl Graph_OperationIterator_const_Operation_const_Graph {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_.op_ne(other.index_) }
}

impl Graph_OperationIterator_Operation_Graph {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_.op_ne(other.index_) }
}

impl Graph {
    #[inline]
    pub unsafe fn AllOperations(this: *mut Self) -> iterator_range_2d0e {
        Self::operations_OpIndex_OpIndex(this, Self::BeginIndex(this), Self::EndIndex(this))
    }

    #[inline]
    pub unsafe fn AllOperations_const(this: *const Self) -> iterator_range_b68d {
        Self::operations_OpIndex_OpIndex_const(this, Self::BeginIndex(this), Self::EndIndex(this))
    }

    #[inline]
    pub unsafe fn AllOperationIndices(this: *const Self) -> iterator_range_OpIndexIterator {
        Self::OperationIndices_OpIndex(this, Self::BeginIndex(this), Self::EndIndex(this))
    }

    #[inline]
    pub unsafe fn operations(this: *mut Self, block: *const Block) -> iterator_range_2d0e {
        Self::operations_OpIndex_OpIndex(this, (*block).begin_, (*block).end_)
    }

    #[inline]
    pub unsafe fn operations_const(this: *const Self, block: *const Block) -> iterator_range_b68d {
        Self::operations_OpIndex_OpIndex_const(this, (*block).begin_, (*block).end_)
    }

    #[inline]
    pub unsafe fn OperationIndices(this: *const Self, block: *const Block) -> iterator_range_OpIndexIterator {
        Self::OperationIndices_OpIndex(this, (*block).begin_, (*block).end_)
    }

    #[inline]
    pub unsafe fn operations_OpIndex_OpIndex_const(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range_b68d {
        iterator_range_b68d::new(
            Graph_OperationIterator_const_Operation_const_Graph::new(begin, this),
            Graph_OperationIterator_const_Operation_const_Graph::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn operations_OpIndex_OpIndex(this: *mut Self, begin: OpIndex, end: OpIndex) -> iterator_range_2d0e {
        iterator_range_2d0e::new(
            Graph_OperationIterator_Operation_Graph::new(begin, this),
            Graph_OperationIterator_Operation_Graph::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn OperationIndices_OpIndex(
        this: *const Self,
        begin: OpIndex,
        end: OpIndex,
    ) -> iterator_range_OpIndexIterator {
        iterator_range_OpIndexIterator::new(
            Graph_OpIndexIterator::new(begin, this),
            Graph_OpIndexIterator::new(end, this),
        )
    }

    #[inline]
    pub unsafe fn blocks(this: *mut Self) -> iterator_range_DerefPtrIterator_Block {
        iterator_range_DerefPtrIterator_Block::new(
            DerefPtrIterator_Block::new(ZoneVector_Block_ptr::data(&raw mut (*this).bound_blocks_)),
            DerefPtrIterator_Block::new(
                ZoneVector_Block_ptr::data(&raw mut (*this).bound_blocks_)
                    .add(ZoneVector_Block_ptr::size(&raw const (*this).bound_blocks_)),
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks_const(this: *const Self) -> iterator_range_DerefPtrIterator_const_Block {
        iterator_range_DerefPtrIterator_const_Block::new(
            DerefPtrIterator_const_Block::new(
                ZoneVector_Block_ptr::data_const(&raw const (*this).bound_blocks_) as *const *const Block
            ),
            DerefPtrIterator_const_Block::new(
                ZoneVector_Block_ptr::data_const(&raw const (*this).bound_blocks_)
                    .add(ZoneVector_Block_ptr::size(&raw const (*this).bound_blocks_))
                    as *const *const Block,
            ),
        )
    }

    #[inline]
    pub unsafe fn blocks_vector(this: *const Self) -> *const ZoneVector_Block_ptr { &raw const (*this).bound_blocks_ }

    #[inline]
    pub unsafe fn IsLoopBackedge(this: *const Self, op: *const GotoOp) -> bool {
        Block::begin((*op).destination).op_le(Self::Index(this, &raw const (*op).base.base.base))
    }

    #[inline]
    pub unsafe fn source_positions_const(this: *const Self) -> *const GrowingOpIndexSidetable_SourcePosition {
        &raw const (*this).source_positions_
    }

    #[inline]
    pub unsafe fn source_positions(this: *mut Self) -> *mut GrowingOpIndexSidetable_SourcePosition {
        &raw mut (*this).source_positions_
    }

    #[inline]
    pub unsafe fn operation_origins(this: *mut Self) -> *mut GrowingOpIndexSidetable_OpIndex {
        &raw mut (*this).operation_origins_
    }

    #[inline]
    pub unsafe fn DominatorTreeDepth(this: *const Self) -> u32 { (*this).dominator_tree_depth_ }

    #[inline]
    pub unsafe fn max_merge_pred_count(this: *const Self) -> u32 { (*this).max_merge_pred_count_ }

    #[inline]
    pub unsafe fn operation_types_const(this: *const Self) -> *const GrowingOpIndexSidetable_Type {
        &raw const (*this).operation_types_
    }

    #[inline]
    pub unsafe fn operation_types(this: *mut Self) -> *mut GrowingOpIndexSidetable_Type {
        &raw mut (*this).operation_types_
    }

    #[inline]
    pub unsafe fn ReorderBlocks(this: *mut Self, permutation: Vector_u32) {
        ZoneVector_Block_ptr::resize(
            &raw mut (*this).block_permutation_,
            ZoneVector_Block_ptr::size(&raw const (*this).bound_blocks_),
        );
        swap_ZoneVector_Block_ptr(&raw mut (*this).block_permutation_, &raw mut (*this).bound_blocks_);
        for i in 0..permutation.size() {
            *ZoneVector_Block_ptr::op_index(&raw mut (*this).bound_blocks_, i) =
                *ZoneVector_Block_ptr::op_index(&raw mut (*this).block_permutation_, *permutation.op_index(i) as usize);
            (**ZoneVector_Block_ptr::op_index(&raw mut (*this).bound_blocks_, i)).index_ =
                BlockIndex::new_u32(i as u32);
        }
    }

    #[inline]
    pub unsafe fn GetOrCreateCompanion(this: *mut Self) -> *mut Self {
        if (*this).companion_.is_null() {
            (*this).companion_ = Zone::New_Graph_5f07(
                (*this).graph_zone_,
                &raw mut (*this).graph_zone_,
                &raw mut (*this).origin_,
                &mut OperationBuffer::size(&raw const (*this).operations_),
            );
        }
        (*this).companion_
    }

    // Swap the graph with its companion graph to turn the output of one phase
    // into the input of the next phase.
    #[inline]
    pub unsafe fn SwapWithCompanion(this: *mut Self) {
        let companion: *mut Self = Self::GetOrCreateCompanion(this);
        swap_OperationBuffer(&raw mut (*this).operations_, &raw mut (*companion).operations_);
        swap_ZoneVector_Block_ptr(&raw mut (*this).bound_blocks_, &raw mut (*companion).bound_blocks_);
        swap_Vector_Block_ptr(&raw mut (*this).all_blocks_, &raw mut (*companion).all_blocks_);
        swap_usize(&raw mut (*this).next_block_, &raw mut (*companion).next_block_);
        swap_ZoneVector_Block_ptr(&raw mut (*this).block_permutation_, &raw mut (*companion).block_permutation_);
        swap_Zone_ptr(&raw mut (*this).graph_zone_, &raw mut (*companion).graph_zone_);
        swap_u32(&raw mut (*this).max_merge_pred_count_, &raw mut (*companion).max_merge_pred_count_);
        GrowingOpIndexSidetable_BlockIndex::SwapData(&raw mut (*this).op_to_block_, &raw mut (*companion).op_to_block_);
        GrowingOpIndexSidetable_SourcePosition::SwapData(
            &raw mut (*this).source_positions_,
            &raw mut (*companion).source_positions_,
        );
        GrowingOpIndexSidetable_OpIndex::SwapData(
            &raw mut (*this).operation_origins_,
            &raw mut (*companion).operation_origins_,
        );
        GrowingOpIndexSidetable_Type::SwapData(
            &raw mut (*this).operation_types_,
            &raw mut (*companion).operation_types_,
        );
        // Reseting phase-specific fields.
        (*this).loop_unrolling_analyzer_ = std::ptr::null_mut::<LoopUnrollingAnalyzer>();
        raw_hash_set_1128::clear(&raw mut (*this).stack_checks_to_remove_.base.base);
    }

    #[inline]
    pub unsafe fn set_loop_unrolling_analyzer(this: *mut Self, loop_unrolling_analyzer: *mut LoopUnrollingAnalyzer) {
        (*this).loop_unrolling_analyzer_ = loop_unrolling_analyzer;
    }

    #[inline]
    pub unsafe fn loop_unrolling_analyzer(this: *const Self) -> *mut LoopUnrollingAnalyzer {
        (*this).loop_unrolling_analyzer_
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove(this: *mut Self) -> *mut ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
        &raw mut (*this).stack_checks_to_remove_
    }

    #[inline]
    pub unsafe fn stack_checks_to_remove_const(
        this: *const Self,
    ) -> *const ZoneAbslFlatHashSet_u32_Hash_u32_equal_to_u32 {
        &raw const (*this).stack_checks_to_remove_
    }

    #[inline]
    pub unsafe fn has_profile(this: *const Self) -> bool { (*this).has_profile_ }

    #[inline]
    pub unsafe fn set_has_profile(this: *mut Self) { (*this).has_profile_ = true; }

    #[inline]
    pub unsafe fn IncrementInputUses_AbortCSADcheckOp(this: *mut Self, op: *const AbortCSADcheckOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_AbortCSADcheckOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AllocateOp(this: *mut Self, op: *const AllocateOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_AllocateOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AnyConvertExternOp(this: *mut Self, op: *const AnyConvertExternOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_AnyConvertExternOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ArgumentsLengthOp(this: *mut Self, op: *const ArgumentsLengthOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ArgumentsLengthOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ArrayAtomicRMWOp(this: *mut Self, op: *const ArrayAtomicRMWOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ArrayAtomicRMWOp::inputs_const(op as *const OperationT_ArrayAtomicRMWOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ArrayGetOp(this: *mut Self, op: *const ArrayGetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ArrayGetOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ArrayLengthOp(this: *mut Self, op: *const ArrayLengthOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ArrayLengthOp::inputs_const(op as *const OperationT_ArrayLengthOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ArraySetOp(this: *mut Self, op: *const ArraySetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ArraySetOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AssertNotNullOp(this: *mut Self, op: *const AssertNotNullOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_AssertNotNullOp::inputs_const(op as *const OperationT_AssertNotNullOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AssumeMapOp(this: *mut Self, op: *const AssumeMapOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_AssumeMapOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AtomicRMWOp(this: *mut Self, op: *const AtomicRMWOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_AtomicRMWOp::inputs_const(op as *const OperationT_AtomicRMWOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_AtomicWord32PairOp(this: *mut Self, op: *const AtomicWord32PairOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_AtomicWord32PairOp::inputs_const(op as *const OperationT_AtomicWord32PairOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_BigIntBinopOp(this: *mut Self, op: *const BigIntBinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_BigIntBinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_BigIntComparisonOp(this: *mut Self, op: *const BigIntComparisonOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_BigIntComparisonOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_BigIntUnaryOp(this: *mut Self, op: *const BigIntUnaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_BigIntUnaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_BitcastWord32PairToFloat64Op(
        this: *mut Self,
        op: *const BitcastWord32PairToFloat64Op,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_BitcastWord32PairToFloat64Op::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_BranchOp(this: *mut Self, op: *const BranchOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_BranchOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CallOp(this: *mut Self, op: *const CallOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CallOp::inputs_const(op as *const OperationT_CallOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CatchBlockBeginOp(this: *mut Self, op: *const CatchBlockBeginOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CatchBlockBeginOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ChangeOp(this: *mut Self, op: *const ChangeOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ChangeOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ChangeOrDeoptOp(this: *mut Self, op: *const ChangeOrDeoptOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ChangeOrDeoptOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckEqualsInternalizedStringOp(
        this: *mut Self,
        op: *const CheckEqualsInternalizedStringOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CheckEqualsInternalizedStringOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckExceptionOp(this: *mut Self, op: *const CheckExceptionOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CheckExceptionOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckHomomorphicOp(this: *mut Self, op: *const CheckHomomorphicOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CheckHomomorphicOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckMaglevTypeOp(this: *mut Self, op: *const CheckMaglevTypeOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CheckMaglevTypeOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckMapsOp(this: *mut Self, op: *const CheckMapsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CheckMapsOp::inputs_const(op as *const OperationT_CheckMapsOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckTurboshaftTypeOfOp(this: *mut Self, op: *const CheckTurboshaftTypeOfOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CheckTurboshaftTypeOfOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CheckedClosureOp(this: *mut Self, op: *const CheckedClosureOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CheckedClosureOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CommentOp(this: *mut Self, op: *const CommentOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CommentOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_CompareMapsOp(this: *mut Self, op: *const CompareMapsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_CompareMapsOp::inputs_const(op as *const OperationT_CompareMapsOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ComparisonOp(this: *mut Self, op: *const ComparisonOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ComparisonOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ConstantOp(this: *mut Self, op: *const ConstantOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ConstantOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ConvertJSPrimitiveToObjectOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToObjectOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ConvertJSPrimitiveToObjectOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ConvertJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const ConvertJSPrimitiveToUntaggedOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ConvertJSPrimitiveToUntaggedOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_b13b(this: *mut Self, op: *const ConvertJSPrimitiveToUntaggedOrDeoptOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_83b8::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ConvertOp(this: *mut Self, op: *const ConvertOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ConvertOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ConvertUntaggedToJSPrimitiveOp(
        this: *mut Self,
        op: *const ConvertUntaggedToJSPrimitiveOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ConvertUntaggedToJSPrimitiveOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ConvertWordToSmiOrDeoptOp(this: *mut Self, op: *const ConvertWordToSmiOrDeoptOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ConvertWordToSmiOrDeoptOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DeadOp(this: *mut Self, op: *const DeadOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_DeadOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DebugBreakOp(this: *mut Self, op: *const DebugBreakOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_DebugBreakOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DebugPrintOp(this: *mut Self, op: *const DebugPrintOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_DebugPrintOp::inputs_const(op as *const OperationT_DebugPrintOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DeoptimizeIfOp(this: *mut Self, op: *const DeoptimizeIfOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_DeoptimizeIfOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DeoptimizeOp(this: *mut Self, op: *const DeoptimizeOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_DeoptimizeOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DidntThrowOp(this: *mut Self, op: *const DidntThrowOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_DidntThrowOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_DoubleArrayMinMaxOp(this: *mut Self, op: *const DoubleArrayMinMaxOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_DoubleArrayMinMaxOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_EnsureWritableFastElementsOp(
        this: *mut Self,
        op: *const EnsureWritableFastElementsOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_EnsureWritableFastElementsOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ExternConvertAnyOp(this: *mut Self, op: *const ExternConvertAnyOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ExternConvertAnyOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FastApiCallOp(this: *mut Self, op: *const FastApiCallOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_FastApiCallOp::inputs_const(op as *const OperationT_FastApiCallOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FindOrderedHashEntryOp(this: *mut Self, op: *const FindOrderedHashEntryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_FindOrderedHashEntryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Float64SameValueOp(this: *mut Self, op: *const Float64SameValueOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Float64SameValueOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FloatBinopOp(this: *mut Self, op: *const FloatBinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_FloatBinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FloatIsOp(this: *mut Self, op: *const FloatIsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_FloatIsOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FloatUnaryOp(this: *mut Self, op: *const FloatUnaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_FloatUnaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FrameConstantOp(this: *mut Self, op: *const FrameConstantOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_FrameConstantOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_FrameStateOp(this: *mut Self, op: *const FrameStateOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_FrameStateOp::inputs_const(op as *const OperationT_FrameStateOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_GenericBinopOp(this: *mut Self, op: *const GenericBinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_GenericBinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_GenericUnopOp(this: *mut Self, op: *const GenericUnopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_GenericUnopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_5a73(this: *mut Self, op: *const GetContinuationPreservedEmbedderDataOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_b460::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_GlobalGetOp(this: *mut Self, op: *const GlobalGetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_GlobalGetOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_GlobalSetOp(this: *mut Self, op: *const GlobalSetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_GlobalSetOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_GotoOp(this: *mut Self, op: *const GotoOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_GotoOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_IsNullOp(this: *mut Self, op: *const IsNullOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_IsNullOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_IsRootConstantOp(this: *mut Self, op: *const IsRootConstantOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_IsRootConstantOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_JSStackCheckOp(this: *mut Self, op: *const JSStackCheckOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_JSStackCheckOp::inputs_const(op as *const OperationT_JSStackCheckOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadDataViewElementOp(this: *mut Self, op: *const LoadDataViewElementOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadDataViewElementOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadDictionaryFieldOp(this: *mut Self, op: *const LoadDictionaryFieldOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadDictionaryFieldOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadExternalPointerOp(this: *mut Self, op: *const LoadExternalPointerOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadExternalPointerOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadFieldByIndexOp(this: *mut Self, op: *const LoadFieldByIndexOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadFieldByIndexOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadMessageOp(this: *mut Self, op: *const LoadMessageOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadMessageOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadOp(this: *mut Self, op: *const LoadOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadOp::inputs_const(op as *const OperationT_LoadOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadRootRegisterOp(this: *mut Self, op: *const LoadRootRegisterOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadRootRegisterOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadStackArgumentOp(this: *mut Self, op: *const LoadStackArgumentOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadStackArgumentOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadStackPointerOp(this: *mut Self, op: *const LoadStackPointerOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadStackPointerOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadTrustedPointerOp(this: *mut Self, op: *const LoadTrustedPointerOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadTrustedPointerOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_LoadTypedElementOp(this: *mut Self, op: *const LoadTypedElementOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_LoadTypedElementOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_MajorGCForCompilerTestingOp(
        this: *mut Self,
        op: *const MajorGCForCompilerTestingOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_MajorGCForCompilerTestingOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_MakeTupleOp(this: *mut Self, op: *const MakeTupleOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
    }

    #[inline]
    pub unsafe fn IncrementInputUses_MaybeGrowFastElementsOp(this: *mut Self, op: *const MaybeGrowFastElementsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_MaybeGrowFastElementsOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_MemoryBarrierOp(this: *mut Self, op: *const MemoryBarrierOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_MemoryBarrierOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_MemoryCopyOp(this: *mut Self, op: *const MemoryCopyOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_MemoryCopyOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_MemoryFillOp(this: *mut Self, op: *const MemoryFillOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_MemoryFillOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_NewArgumentsElementsOp(this: *mut Self, op: *const NewArgumentsElementsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_NewArgumentsElementsOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_NewArrayOp(this: *mut Self, op: *const NewArrayOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_NewArrayOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_NewConsStringOp(this: *mut Self, op: *const NewConsStringOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_NewConsStringOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_NullOp(this: *mut Self, op: *const NullOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_NullOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ObjectIsNumericValueOp(this: *mut Self, op: *const ObjectIsNumericValueOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ObjectIsNumericValueOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ObjectIsOp(this: *mut Self, op: *const ObjectIsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ObjectIsOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_OsrValueOp(this: *mut Self, op: *const OsrValueOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_OsrValueOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_OverflowCheckedBinopOp(this: *mut Self, op: *const OverflowCheckedBinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_OverflowCheckedBinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_OverflowCheckedUnaryOp(this: *mut Self, op: *const OverflowCheckedUnaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_OverflowCheckedUnaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ParameterOp(this: *mut Self, op: *const ParameterOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ParameterOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_PauseOp(this: *mut Self, op: *const PauseOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_PauseOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_PendingLoopPhiOp(this: *mut Self, op: *const PendingLoopPhiOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_PendingLoopPhiOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_PhiOp(this: *mut Self, op: *const PhiOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_PhiOp::inputs_const(op as *const OperationT_PhiOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_PrepareForLoopOp(this: *mut Self, op: *const PrepareForLoopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_PrepareForLoopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ProcessWasmArgumentOp(this: *mut Self, op: *const ProcessWasmArgumentOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ProcessWasmArgumentOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ProjectionOp(this: *mut Self, op: *const ProjectionOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ProjectionOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_RetainOp(this: *mut Self, op: *const RetainOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_RetainOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ReturnOp(this: *mut Self, op: *const ReturnOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ReturnOp::inputs_const(op as *const OperationT_ReturnOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_RootConstantOp(this: *mut Self, op: *const RootConstantOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_RootConstantOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_RttCanonOp(this: *mut Self, op: *const RttCanonOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_RttCanonOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_RuntimeAbortOp(this: *mut Self, op: *const RuntimeAbortOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_RuntimeAbortOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_SameValueOp(this: *mut Self, op: *const SameValueOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_SameValueOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_SelectOp(this: *mut Self, op: *const SelectOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_SelectOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_4c61(this: *mut Self, op: *const SetContinuationPreservedEmbedderDataOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ce60::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_SetStackPointerOp(this: *mut Self, op: *const SetStackPointerOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_SetStackPointerOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ShiftOp(this: *mut Self, op: *const ShiftOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ShiftOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128BinopOp(this: *mut Self, op: *const Simd128BinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128BinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128ConstantOp(this: *mut Self, op: *const Simd128ConstantOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128ConstantOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128ExtractLaneOp(this: *mut Self, op: *const Simd128ExtractLaneOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128ExtractLaneOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128LaneMemoryOp(this: *mut Self, op: *const Simd128LaneMemoryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128LaneMemoryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128LoadPairDeinterleaveOp(
        this: *mut Self,
        op: *const Simd128LoadPairDeinterleaveOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128LoadPairDeinterleaveOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128LoadTransformOp(this: *mut Self, op: *const Simd128LoadTransformOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128LoadTransformOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128MoveLaneOp(this: *mut Self, op: *const Simd128MoveLaneOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128MoveLaneOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128ReduceOp(this: *mut Self, op: *const Simd128ReduceOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128ReduceOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128ReplaceLaneOp(this: *mut Self, op: *const Simd128ReplaceLaneOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128ReplaceLaneOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128ShiftOp(this: *mut Self, op: *const Simd128ShiftOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128ShiftOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128ShuffleOp(this: *mut Self, op: *const Simd128ShuffleOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128ShuffleOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128SplatOp(this: *mut Self, op: *const Simd128SplatOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128SplatOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128TernaryOp(this: *mut Self, op: *const Simd128TernaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128TernaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128TestOp(this: *mut Self, op: *const Simd128TestOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128TestOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd128UnaryOp(this: *mut Self, op: *const Simd128UnaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd128UnaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256BinopOp(this: *mut Self, op: *const Simd256BinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256BinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256ConstantOp(this: *mut Self, op: *const Simd256ConstantOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256ConstantOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256Extract128LaneOp(this: *mut Self, op: *const Simd256Extract128LaneOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256Extract128LaneOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256LoadTransformOp(this: *mut Self, op: *const Simd256LoadTransformOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256LoadTransformOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256ShiftOp(this: *mut Self, op: *const Simd256ShiftOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256ShiftOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256ShufdOp(this: *mut Self, op: *const Simd256ShufdOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256ShufdOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256ShufpsOp(this: *mut Self, op: *const Simd256ShufpsOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256ShufpsOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256SplatOp(this: *mut Self, op: *const Simd256SplatOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256SplatOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256TernaryOp(this: *mut Self, op: *const Simd256TernaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256TernaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256UnaryOp(this: *mut Self, op: *const Simd256UnaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256UnaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Simd256UnpackOp(this: *mut Self, op: *const Simd256UnpackOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Simd256UnpackOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_SimdPack128To256Op(this: *mut Self, op: *const SimdPack128To256Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_SimdPack128To256Op::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StackPointerGreaterThanOp(this: *mut Self, op: *const StackPointerGreaterThanOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StackPointerGreaterThanOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StackSlotOp(this: *mut Self, op: *const StackSlotOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StackSlotOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StaticAssertOp(this: *mut Self, op: *const StaticAssertOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StaticAssertOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StoreDataViewElementOp(this: *mut Self, op: *const StoreDataViewElementOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StoreDataViewElementOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StoreMessageOp(this: *mut Self, op: *const StoreMessageOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StoreMessageOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StoreOp(this: *mut Self, op: *const StoreOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StoreOp::inputs_const(op as *const OperationT_StoreOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StoreTypedElementOp(this: *mut Self, op: *const StoreTypedElementOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StoreTypedElementOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringAsWtf16Op(this: *mut Self, op: *const StringAsWtf16Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringAsWtf16Op::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringAtOp(this: *mut Self, op: *const StringAtOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringAtOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringComparisonOp(this: *mut Self, op: *const StringComparisonOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringComparisonOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringConcatOp(this: *mut Self, op: *const StringConcatOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringConcatOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringFromCodePointAtOp(this: *mut Self, op: *const StringFromCodePointAtOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringFromCodePointAtOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringIndexOfOp(this: *mut Self, op: *const StringIndexOfOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringIndexOfOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringLengthOp(this: *mut Self, op: *const StringLengthOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringLengthOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringLocaleCompareIntlOp(this: *mut Self, op: *const StringLocaleCompareIntlOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringLocaleCompareIntlOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringOrOddballStrictEqualOp(
        this: *mut Self,
        op: *const StringOrOddballStrictEqualOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringOrOddballStrictEqualOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringPrepareForGetCodeUnitOp(
        this: *mut Self,
        op: *const StringPrepareForGetCodeUnitOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringPrepareForGetCodeUnitOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringSliceOp(this: *mut Self, op: *const StringSliceOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringSliceOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringSubstringOp(this: *mut Self, op: *const StringSubstringOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringSubstringOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StringToCaseIntlOp(this: *mut Self, op: *const StringToCaseIntlOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StringToCaseIntlOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StructAtomicRMWOp(this: *mut Self, op: *const StructAtomicRMWOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StructAtomicRMWOp::inputs_const(op as *const OperationT_StructAtomicRMWOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StructGetOp(this: *mut Self, op: *const StructGetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StructGetOp::inputs_const(op as *const OperationT_StructGetOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_StructSetOp(this: *mut Self, op: *const StructSetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_StructSetOp::inputs_const(op as *const OperationT_StructSetOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_SwitchOp(this: *mut Self, op: *const SwitchOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_SwitchOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TaggedBitcastOp(this: *mut Self, op: *const TaggedBitcastOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TaggedBitcastOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TailCallOp(this: *mut Self, op: *const TailCallOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TailCallOp::inputs_const(op as *const OperationT_TailCallOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ToNumberOrNumericOp(this: *mut Self, op: *const ToNumberOrNumericOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_ToNumberOrNumericOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TransitionAndStoreArrayElementOp(
        this: *mut Self,
        op: *const TransitionAndStoreArrayElementOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TransitionAndStoreArrayElementOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TransitionElementsKindOp(this: *mut Self, op: *const TransitionElementsKindOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TransitionElementsKindOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_ef69(this: *mut Self, op: *const TransitionElementsKindOrCheckMapOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_f9dd::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TrapIfOp(this: *mut Self, op: *const TrapIfOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TrapIfOp::inputs_const(op as *const OperationT_TrapIfOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TruncateJSPrimitiveToUntaggedOp(
        this: *mut Self,
        op: *const TruncateJSPrimitiveToUntaggedOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TruncateJSPrimitiveToUntaggedOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_cf60(this: *mut Self, op: *const TruncateJSPrimitiveToWord32OrDeoptOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_8435::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TryChangeOp(this: *mut Self, op: *const TryChangeOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TryChangeOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_TypedArrayLengthOp(this: *mut Self, op: *const TypedArrayLengthOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_TypedArrayLengthOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_UnreachableOp(this: *mut Self, op: *const UnreachableOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_UnreachableOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmAllocateArrayOp(this: *mut Self, op: *const WasmAllocateArrayOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmAllocateArrayOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmAllocateStructOp(this: *mut Self, op: *const WasmAllocateStructOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmAllocateStructOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmFXArgBufferOp(this: *mut Self, op: *const WasmFXArgBufferOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmFXArgBufferOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmIncCoverageCounterOp(this: *mut Self, op: *const WasmIncCoverageCounterOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmIncCoverageCounterOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmRefFuncOp(this: *mut Self, op: *const WasmRefFuncOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmRefFuncOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmStackCheckOp(this: *mut Self, op: *const WasmStackCheckOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmStackCheckOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmTrapOp(this: *mut Self, op: *const WasmTrapOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmTrapOp::inputs_const(op as *const OperationT_WasmTrapOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmTypeAnnotationOp(this: *mut Self, op: *const WasmTypeAnnotationOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmTypeAnnotationOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmTypeCastOp(this: *mut Self, op: *const WasmTypeCastOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmTypeCastOp::inputs_const(op as *const OperationT_WasmTypeCastOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WasmTypeCheckOp(this: *mut Self, op: *const WasmTypeCheckOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WasmTypeCheckOp::inputs_const(op as *const OperationT_WasmTypeCheckOp);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WeakCollectionGetOp(this: *mut Self, op: *const WeakCollectionGetOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WeakCollectionGetOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Word32PairBinopOp(this: *mut Self, op: *const Word32PairBinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Word32PairBinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Word64Add3Op(this: *mut Self, op: *const Word64Add3Op) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Word64Add3Op::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Word64AddSub128BinopOp(this: *mut Self, op: *const Word64AddSub128BinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Word64AddSub128BinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_Word64MulWideOp(this: *mut Self, op: *const Word64MulWideOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_Word64MulWideOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WordBinopDeoptOnOverflowOp(
        this: *mut Self,
        op: *const WordBinopDeoptOnOverflowOp,
    ) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WordBinopDeoptOnOverflowOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WordBinopOp(this: *mut Self, op: *const WordBinopOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WordBinopOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn IncrementInputUses_WordUnaryOp(this: *mut Self, op: *const WordUnaryOp) {
        // MakeTupleOp is a synthetic meta-operation used only to bundle
        // multi-output projections during graph building; it does not represent a
        // real dataflow use.
        let range_1 = OperationT_WordUnaryOp::inputs_const(&raw const (*op).base.base);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Incr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline]
    pub unsafe fn DecrementInputUses(this: *mut Self, op: *const Operation) {
        // Avoid underflow since synthetic MakeTupleOp inputs are not use-counted.
        if Operation::Is_MakeTupleOp(op) {
            return;
        }
        let range_1 = Operation::inputs(op);
        for input in rt::values(range_1.begin(), range_1.end()) {
            SaturatedUint8::Decr(&raw mut (*Self::Get(this, input)).saturated_use_count);
        }
    }

    #[inline(never)]
    pub unsafe fn AllocateNewBlocks(this: *mut Self) {
        let kMinCapacity: usize = 32;
        let next_capacity: usize = kMinCapacity.max((*this).all_blocks_.size().wrapping_mul(2));
        let new_block_count: usize = next_capacity.wrapping_sub((*this).all_blocks_.size());
        let block_storage = Zone::AllocateVector_Block_Block_array((*this).graph_zone_, new_block_count);
        let new_all_blocks = Zone::AllocateVector_Block_ptr_Block_ptr_array((*this).graph_zone_, next_capacity);
        __Cr_copy_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_Block_ptr_ptr_128_bdf63(
            (*this).all_blocks_.begin(),
            (*this).all_blocks_.end(),
            new_all_blocks.begin(),
        );
        let insert_begin: *mut *mut Block = new_all_blocks.begin().add((*this).all_blocks_.size());
        for i in 0..new_block_count {
            *insert_begin.add(i) = block_storage.op_index(i);
        }
        let old_all_blocks = (*this).all_blocks_;
        (*this).all_blocks_ = new_all_blocks;
        if !old_all_blocks.empty() {
            Zone::DeleteArray_Block_ptr_Block_ptr_array(
                (*this).graph_zone_,
                old_all_blocks.data(),
                old_all_blocks.length() as usize,
            );
        }
        ZoneVector_Block_ptr::reserve(&raw mut (*this).bound_blocks_, (*this).all_blocks_.size());
    }

    #[inline(never)]
    pub unsafe fn GrowAndNewBlock(this: *mut Self, kind: Block_Kind, origin: *const Block) -> *mut Block {
        Self::AllocateNewBlocks(this);
        Self::NewBlockUnchecked(this, kind, origin)
    }
}

#[inline(always)]
pub unsafe fn AllocateOpStorage(graph: *mut Graph, slot_count: usize) -> *mut usize {
    Graph::Allocate(graph, slot_count)
}

impl Block {
    #[inline(always)]
    pub unsafe fn FirstOperation(this: *const Self, graph: *const Graph) -> *const Operation {
        Graph::Get_const(graph, (*this).begin_)
    }

    #[inline(always)]
    pub unsafe fn turboshaft_LastOperation_Graph_ref_const_7c866(
        this: *const Self,
        graph: *const Graph,
    ) -> *const Operation {
        Graph::Get_const(graph, Graph::PreviousIndex(graph, Self::end(this)))
    }

    #[inline(always)]
    pub unsafe fn turboshaft_LastOperation_Graph_ref_const_70277(
        this: *const Self,
        graph: *mut Graph,
    ) -> *mut Operation {
        Graph::Get(graph, Graph::PreviousIndex(graph, Self::end(this)))
    }

    #[inline(always)]
    pub unsafe fn HasPhis(this: *const Self, graph: *const Graph) -> bool {
        let range_1 = Graph::operations_const(graph, this);
        let mut begin_1 = iterator_range_b68d::begin(&raw const range_1);
        let end_1 = iterator_range_b68d::end(&raw const range_1);
        while begin_1.op_ne(end_1) {
            let op: *const Operation = Graph_OperationIterator_const_Operation_const_Graph::op_deref(&raw mut begin_1);
            if Operation::Is_PhiOp(op) {
                return true;
            }
            Graph_OperationIterator_const_Operation_const_Graph::op_inc(&raw mut begin_1);
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintAsBlockHeader {
    pub block: *const Block,
    pub block_id: BlockIndex,
    pub has_profile: bool,
}

impl PrintAsBlockHeader {
    #[inline]
    pub unsafe fn new(block: *const Block, has_profile: bool) -> Self {
        Self { block, block_id: Block::index(block), has_profile }
    }
}

impl Block {
    #[inline]
    pub unsafe fn ComputeDominator(this: *mut Self) -> u32 {
        if Self::LastPredecessor(this).is_null() {
            // If the block has no predecessors, then it's the start block. We create a
            // jmp_ edge to itself, so that the SetDominator algorithm does not need a
            // special case for when the start block is reached.
            RandomAccessStackDominatorNode_Block::SetAsDominatorRoot(this as *mut RandomAccessStackDominatorNode_Block);
        } else {
            let mut dominator = Self::LastPredecessor(this);
            let mut pred = Self::NeighboringPredecessor(dominator);
            while !pred.is_null() {
                dominator = RandomAccessStackDominatorNode_Block::GetCommonDominator(
                    dominator as *const RandomAccessStackDominatorNode_Block,
                    pred as *mut RandomAccessStackDominatorNode_Block,
                );
                pred = Self::NeighboringPredecessor(pred);
            }
            RandomAccessStackDominatorNode_Block::SetDominator(
                this as *mut RandomAccessStackDominatorNode_Block,
                dominator,
            );
        }
        RandomAccessStackDominatorNode_Block::Depth(this as *const RandomAccessStackDominatorNode_Block) as u32
    }
}

impl RandomAccessStackDominatorNode_Block {
    #[inline]
    pub unsafe fn SetAsDominatorRoot(this: *mut Self) {
        (*this).jmp_ = this as *mut Block;
        (*this).nxt_ = std::ptr::null_mut::<Block>();
        (*this).len_ = 0;
        (*this).jmp_len_ = 0;
    }

    #[inline]
    pub unsafe fn SetDominator(this: *mut Self, dominator: *mut Block) {
        // Determining the jmp pointer
        let mut t = (*dominator).base.jmp_;
        if (*dominator).base.len_.wrapping_sub((*t).base.len_) == (*t).base.len_.wrapping_sub((*t).base.jmp_len_) {
            t = (*t).base.jmp_;
        } else {
            t = dominator;
        }
        // Initializing fields
        (*this).nxt_ = dominator;
        (*this).jmp_ = t;
        (*this).len_ = (*dominator).base.len_.wrapping_add(1);
        (*this).jmp_len_ = (*(*this).jmp_).base.len_;
        DominatorForwardTreeNode_Block::AddChild(dominator as *mut DominatorForwardTreeNode_Block, this as *mut Block);
    }

    #[inline]
    pub unsafe fn GetCommonDominator(this: *const Self, other: *mut Self) -> *mut Block {
        let mut a = this;
        let mut b = other as *const Self;
        if (*b).len_ > (*a).len_ {
            // Swapping |a| and |b| so that |a| always has a greater length.
            swap_5126(&raw mut a, &raw mut b);
        }
        // Going up the dominators of |a| in order to reach the level of |b|.
        while (*a).len_ != (*b).len_ {
            if (*a).jmp_len_ >= (*b).len_ {
                a = (*a).jmp_ as *const Self;
            } else {
                a = (*a).nxt_ as *const Self;
            }
        }
        // Going up the dominators of |a| and |b| simultaneously until |a| == |b|
        while a != b {
            if (*a).jmp_ == (*b).jmp_ {
                // We found a common dominator, but we actually want to find the smallest
                // one, so we go down in the current subtree.
                a = (*a).nxt_ as *const Self;
                b = (*b).nxt_ as *const Self;
            } else {
                a = (*a).jmp_ as *const Self;
                b = (*b).jmp_ as *const Self;
            }
        }
        a as *mut Block
    }
}
