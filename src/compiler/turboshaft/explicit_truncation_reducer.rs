// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/explicit-truncation-reducer.h

use crate::include::v8_internal::ExternalPointerTag;
use crate::src::base::small_vector::SmallVector_usize_32;
use crate::src::base::strong_alias::LazyDeoptOnThrow;
use crate::src::base::vector::{
    Vector_Case, Vector_OpIndex, Vector_const_OpIndex, Vector_const_RegisterRepresentation, Vector_const_V_Any,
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
use crate::src::compiler::turboshaft::assembler::Assembler_ee4f;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    OpIndex, OptionalOpIndex, OptionalV_EagerFrameState, OptionalV_LazyFrameState, OptionalV_Map, OptionalV_Word32,
    OptionalV_Word64, V_Any, V_BigInt, V_CallTarget, V_Context, V_EagerFrameState, V_FixedArray, V_Float, V_Float32,
    V_Float64, V_HeapObject, V_JSArray, V_JSFunction, V_JSGlobalProxy, V_JSPrimitive, V_JSReceiver, V_JSTypedArray,
    V_JSWeakCollection, V_LazyFrameState, V_Map, V_Object, V_Simd128, V_Smi, V_String_, V_Undefined,
    V_Union_String__Undefined, V_Untagged, V_Word, V_Word32, V_Word64,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AllocateOp, ArgumentsLengthOp, ArgumentsLengthOp_Kind, AtomicRMWOp, AtomicRMWOp_BinOp,
    AtomicWord32PairOp, AtomicWord32PairOp_Kind, BigIntBinopOp, BigIntBinopOp_Kind, BigIntComparisonOp,
    BigIntComparisonOp_Kind, BigIntUnaryOp, BigIntUnaryOp_Kind, BitcastWord32PairToFloat64Op, BranchOp, CallOp,
    CatchBlockBeginOp, ChangeOp, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp, ChangeOrDeoptOp_Kind,
    CheckEqualsInternalizedStringOp, CheckHomomorphicOp, CheckMapsOp, CheckTurboshaftTypeOfOp, CheckedClosureOp,
    CommentOp, CompareMapsOp, ComparisonOp, ComparisonOp_Kind, ConstantOp, ConstantOp_Kind, ConstantOp_Storage,
    ConvertJSPrimitiveToObjectOp, ConvertJSPrimitiveToUntaggedOp, ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ConvertJSPrimitiveToUntaggedOp_UntaggedKind, ConvertJSPrimitiveToUntaggedOrDeoptOp,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    ConvertOp, ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp, ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind, ConvertWordToSmiOrDeoptOp,
    ConvertWordToSmiOrDeoptOp_InputInterpretation, CreateOperation_0a4d, CreateOperation_13bd, CreateOperation_17d9,
    CreateOperation_1ee2, CreateOperation_205f, CreateOperation_39dd, CreateOperation_3a4f, CreateOperation_3f87,
    CreateOperation_437e, CreateOperation_4593, CreateOperation_4901, CreateOperation_4a6f, CreateOperation_57bb,
    CreateOperation_5b57, CreateOperation_60ad, CreateOperation_60c0, CreateOperation_6102, CreateOperation_622b,
    CreateOperation_65b1, CreateOperation_69f7, CreateOperation_6a55, CreateOperation_6d09, CreateOperation_7281,
    CreateOperation_7d0d, CreateOperation_803e, CreateOperation_8661, CreateOperation_8726, CreateOperation_9623,
    CreateOperation_AbortCSADcheckOp_V_String_, CreateOperation_AllocateOp_1183,
    CreateOperation_ArgumentsLengthOp_Kind_i32, CreateOperation_AtomicRMWOp_f41a, CreateOperation_BigIntBinopOp_b646,
    CreateOperation_BigIntUnaryOp_V_BigInt_Kind, CreateOperation_BranchOp_c239, CreateOperation_CallOp_0adb,
    CreateOperation_CatchBlockBeginOp, CreateOperation_ChangeOp_1cbb, CreateOperation_ChangeOp_6f40,
    CreateOperation_ChangeOp_744f, CreateOperation_ChangeOp_8478, CreateOperation_ChangeOp_b1c7,
    CreateOperation_ChangeOp_c7b6, CreateOperation_ChangeOp_d1d0, CreateOperation_ChangeOp_ea7c,
    CreateOperation_ChangeOrDeoptOp_8a11, CreateOperation_CheckMapsOp_ccb6, CreateOperation_CheckedClosureOp_faee,
    CreateOperation_CommentOp_const_i8_ptr, CreateOperation_CompareMapsOp_acaa, CreateOperation_ComparisonOp_0699,
    CreateOperation_ComparisonOp_45dd, CreateOperation_ComparisonOp_a2aa, CreateOperation_ComparisonOp_b192,
    CreateOperation_ComparisonOp_ffd7, CreateOperation_ConstantOp_Kind_7b60, CreateOperation_ConstantOp_Kind_Float32,
    CreateOperation_ConstantOp_Kind_Float64, CreateOperation_ConstantOp_Kind_Storage,
    CreateOperation_ConstantOp_Kind_Tagged_Smi, CreateOperation_ConstantOp_Kind_c8bb,
    CreateOperation_ConstantOp_Kind_usize, CreateOperation_ConvertOp_V_Object_Kind_Kind, CreateOperation_DebugBreakOp,
    CreateOperation_DeoptimizeIfOp_976d, CreateOperation_DeoptimizeOp_e73a, CreateOperation_FastApiCallOp_233e,
    CreateOperation_FloatBinopOp_6529, CreateOperation_FloatBinopOp_b9a8, CreateOperation_FloatIsOp_6e65,
    CreateOperation_FloatUnaryOp_6a32, CreateOperation_FloatUnaryOp_a7c1, CreateOperation_FrameConstantOp_Kind,
    CreateOperation_FrameStateOp_de82, CreateOperation_GotoOp_Block_ptr_bool, CreateOperation_JSStackCheckOp_adf9,
    CreateOperation_LoadMessageOp_V_Word64, CreateOperation_LoadOp_OpIndex_ef9d, CreateOperation_LoadRootRegisterOp,
    CreateOperation_LoadStackPointerOp, CreateOperation_MajorGCForCompilerTestingOp,
    CreateOperation_MakeTupleOp_Vector_const_V_Any, CreateOperation_MemoryBarrierOp_372a,
    CreateOperation_NewArrayOp_d312, CreateOperation_NewConsStringOp_1f10, CreateOperation_ObjectIsOp_c965,
    CreateOperation_OsrValueOp_i32, CreateOperation_ParameterOp_i32_d238, CreateOperation_PendingLoopPhiOp_c24f,
    CreateOperation_PhiOp_0e1b, CreateOperation_PrepareForLoopOp_49dc, CreateOperation_ProjectionOp_038f,
    CreateOperation_RetainOp_V_Object, CreateOperation_ReturnOp_08ff, CreateOperation_RttCanonOp_e8bd,
    CreateOperation_RuntimeAbortOp_AbortReason, CreateOperation_SameValueOp_c1b4, CreateOperation_SelectOp_0cf4,
    CreateOperation_SelectOp_2c67, CreateOperation_SelectOp_3491, CreateOperation_SelectOp_488f,
    CreateOperation_SelectOp_4ffd, CreateOperation_SetStackPointerOp_V_Word64, CreateOperation_ShiftOp_V_Word32_d7ff,
    CreateOperation_ShiftOp_V_Word64_1878, CreateOperation_ShiftOp_V_Word_d2fd, CreateOperation_Simd128BinopOp_fdc3,
    CreateOperation_Simd128ShiftOp_49fd, CreateOperation_Simd128SplatOp_V_Any_Kind,
    CreateOperation_Simd128TernaryOp_14a6, CreateOperation_Simd128TestOp_V_Simd128_Kind,
    CreateOperation_Simd128UnaryOp_V_Simd128_Kind, CreateOperation_StackSlotOp_i32_i32_bool,
    CreateOperation_StaticAssertOp_dcd2, CreateOperation_StoreMessageOp_V_Word64_V_Object,
    CreateOperation_StoreOp_OpIndex_a619, CreateOperation_StringAtOp_7605, CreateOperation_StringConcatOp_eae4,
    CreateOperation_StringIndexOfOp_829a, CreateOperation_StringLengthOp_V_String_, CreateOperation_SwitchOp_cc92,
    CreateOperation_TaggedBitcastOp_e256, CreateOperation_TailCallOp_918d, CreateOperation_TrapIfOp_0d06,
    CreateOperation_TryChangeOp_734a, CreateOperation_UnreachableOp, CreateOperation_WordBinopOp_50dd,
    CreateOperation_WordBinopOp_616f, CreateOperation_WordUnaryOp_3e56, CreateOperation_WordUnaryOp_abc0,
    CreateOperation_a2bc, CreateOperation_a736, CreateOperation_ad7c, CreateOperation_af33, CreateOperation_b11a,
    CreateOperation_b25b, CreateOperation_b381, CreateOperation_b538, CreateOperation_bd7f, CreateOperation_be1f,
    CreateOperation_cd7a, CreateOperation_d2bb, CreateOperation_d92b, CreateOperation_e086, CreateOperation_e537,
    CreateOperation_e653, CreateOperation_e9e2, CreateOperation_ef3f, CreateOperation_f2cf, CreateOperation_f5ee,
    CreateOperation_f600, CreateOperation_fe05, CreateOperation_febc, DebugBreakOp, DeoptimizeIfOp, DeoptimizeOp,
    DoubleArrayMinMaxOp, DoubleArrayMinMaxOp_Kind, EnsureWritableFastElementsOp, FastApiCallOp, FastApiCallParameters,
    FindOrderedHashEntryOp, FindOrderedHashEntryOp_Kind, FixedArityOperationT_0_ArgumentsLengthOp,
    FixedArityOperationT_0_CatchBlockBeginOp, FixedArityOperationT_0_CommentOp, FixedArityOperationT_0_ConstantOp,
    FixedArityOperationT_0_DebugBreakOp, FixedArityOperationT_0_FrameConstantOp, FixedArityOperationT_0_GotoOp,
    FixedArityOperationT_0_LoadRootRegisterOp, FixedArityOperationT_0_LoadStackPointerOp,
    FixedArityOperationT_0_MajorGCForCompilerTestingOp, FixedArityOperationT_0_MemoryBarrierOp,
    FixedArityOperationT_0_OsrValueOp, FixedArityOperationT_0_ParameterOp, FixedArityOperationT_0_RuntimeAbortOp,
    FixedArityOperationT_0_StackSlotOp, FixedArityOperationT_0_UnreachableOp, FixedArityOperationT_0_d8d6,
    FixedArityOperationT_1_3461, FixedArityOperationT_1_AbortCSADcheckOp, FixedArityOperationT_1_AllocateOp,
    FixedArityOperationT_1_BigIntUnaryOp, FixedArityOperationT_1_BranchOp, FixedArityOperationT_1_ChangeOp,
    FixedArityOperationT_1_CheckTurboshaftTypeOfOp, FixedArityOperationT_1_ConvertJSPrimitiveToUntaggedOp,
    FixedArityOperationT_1_ConvertOp, FixedArityOperationT_1_ConvertUntaggedToJSPrimitiveOp,
    FixedArityOperationT_1_DeoptimizeOp, FixedArityOperationT_1_DoubleArrayMinMaxOp, FixedArityOperationT_1_FloatIsOp,
    FixedArityOperationT_1_FloatUnaryOp, FixedArityOperationT_1_LoadExternalPointerOp,
    FixedArityOperationT_1_LoadMessageOp, FixedArityOperationT_1_NewArgumentsElementsOp,
    FixedArityOperationT_1_NewArrayOp, FixedArityOperationT_1_ObjectIsNumericValueOp,
    FixedArityOperationT_1_ObjectIsOp, FixedArityOperationT_1_OverflowCheckedUnaryOp,
    FixedArityOperationT_1_PendingLoopPhiOp, FixedArityOperationT_1_PrepareForLoopOp,
    FixedArityOperationT_1_ProjectionOp, FixedArityOperationT_1_RetainOp, FixedArityOperationT_1_RttCanonOp,
    FixedArityOperationT_1_SetStackPointerOp, FixedArityOperationT_1_Simd128ExtractLaneOp,
    FixedArityOperationT_1_Simd128SplatOp, FixedArityOperationT_1_Simd128TestOp, FixedArityOperationT_1_Simd128UnaryOp,
    FixedArityOperationT_1_StackPointerGreaterThanOp, FixedArityOperationT_1_StaticAssertOp,
    FixedArityOperationT_1_StringLengthOp, FixedArityOperationT_1_SwitchOp, FixedArityOperationT_1_TaggedBitcastOp,
    FixedArityOperationT_1_TransitionElementsKindOp, FixedArityOperationT_1_TryChangeOp,
    FixedArityOperationT_1_TypedArrayLengthOp, FixedArityOperationT_1_WordUnaryOp, FixedArityOperationT_1_a297,
    FixedArityOperationT_2_951e, FixedArityOperationT_2_BigIntComparisonOp,
    FixedArityOperationT_2_BitcastWord32PairToFloat64Op, FixedArityOperationT_2_ChangeOrDeoptOp,
    FixedArityOperationT_2_CheckHomomorphicOp, FixedArityOperationT_2_CheckedClosureOp,
    FixedArityOperationT_2_ComparisonOp, FixedArityOperationT_2_ConvertWordToSmiOrDeoptOp,
    FixedArityOperationT_2_DeoptimizeIfOp, FixedArityOperationT_2_EnsureWritableFastElementsOp,
    FixedArityOperationT_2_FindOrderedHashEntryOp, FixedArityOperationT_2_Float64SameValueOp,
    FixedArityOperationT_2_FloatBinopOp, FixedArityOperationT_2_LoadFieldByIndexOp,
    FixedArityOperationT_2_LoadStackArgumentOp, FixedArityOperationT_2_LoadTrustedPointerOp,
    FixedArityOperationT_2_OverflowCheckedBinopOp, FixedArityOperationT_2_SameValueOp, FixedArityOperationT_2_ShiftOp,
    FixedArityOperationT_2_Simd128BinopOp, FixedArityOperationT_2_Simd128ReplaceLaneOp,
    FixedArityOperationT_2_Simd128ShiftOp, FixedArityOperationT_2_StoreMessageOp, FixedArityOperationT_2_StringAtOp,
    FixedArityOperationT_2_StringComparisonOp, FixedArityOperationT_2_StringFromCodePointAtOp,
    FixedArityOperationT_2_StringOrOddballStrictEqualOp, FixedArityOperationT_2_WeakCollectionGetOp,
    FixedArityOperationT_2_WordBinopOp, FixedArityOperationT_2_c8bc, FixedArityOperationT_3_487d,
    FixedArityOperationT_3_62d3, FixedArityOperationT_3_BigIntBinopOp,
    FixedArityOperationT_3_ConvertJSPrimitiveToObjectOp, FixedArityOperationT_3_NewConsStringOp,
    FixedArityOperationT_3_SelectOp, FixedArityOperationT_3_Simd128TernaryOp, FixedArityOperationT_3_StringConcatOp,
    FixedArityOperationT_3_StringIndexOfOp, FixedArityOperationT_3_StringSubstringOp,
    FixedArityOperationT_3_StringToCaseIntlOp, FixedArityOperationT_3_WordBinopDeoptOnOverflowOp,
    FixedArityOperationT_3_e1e1, FixedArityOperationT_4_LoadDataViewElementOp,
    FixedArityOperationT_4_LoadDictionaryFieldOp, FixedArityOperationT_4_LoadTypedElementOp,
    FixedArityOperationT_4_Word32PairBinopOp, FixedArityOperationT_5_MaybeGrowFastElementsOp,
    FixedArityOperationT_5_StoreDataViewElementOp, FixedArityOperationT_5_StoreTypedElementOp,
    FixedArityOperationT_6_StringLocaleCompareIntlOp, Float64SameValueOp, FloatBinopOp, FloatBinopOp_Kind, FloatIsOp,
    FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp, FrameConstantOp_Kind, FrameStateOp,
    GetContinuationPreservedEmbedderDataOp, GotoOp, JSStackCheckOp, JSStackCheckOp_Kind, LoadDataViewElementOp,
    LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOp_Kind,
    LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, NewArgumentsElementsOp,
    NewArrayOp, NewArrayOp_Kind, NewConsStringOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOp_InputAssumptions, ObjectIsOp_Kind, OpEffects, Operation, OperationT_83b8, OperationT_8435,
    OperationT_AbortCSADcheckOp, OperationT_AllocateOp, OperationT_ArgumentsLengthOp, OperationT_AtomicRMWOp,
    OperationT_AtomicWord32PairOp, OperationT_BigIntBinopOp, OperationT_BigIntComparisonOp, OperationT_BigIntUnaryOp,
    OperationT_BitcastWord32PairToFloat64Op, OperationT_BranchOp, OperationT_CallOp, OperationT_CatchBlockBeginOp,
    OperationT_ChangeOp, OperationT_ChangeOrDeoptOp, OperationT_CheckEqualsInternalizedStringOp,
    OperationT_CheckHomomorphicOp, OperationT_CheckMapsOp, OperationT_CheckTurboshaftTypeOfOp,
    OperationT_CheckedClosureOp, OperationT_CommentOp, OperationT_CompareMapsOp, OperationT_ComparisonOp,
    OperationT_ConstantOp, OperationT_ConvertJSPrimitiveToObjectOp, OperationT_ConvertJSPrimitiveToUntaggedOp,
    OperationT_ConvertOp, OperationT_ConvertUntaggedToJSPrimitiveOp, OperationT_ConvertWordToSmiOrDeoptOp,
    OperationT_DebugBreakOp, OperationT_DeoptimizeIfOp, OperationT_DeoptimizeOp, OperationT_DoubleArrayMinMaxOp,
    OperationT_EnsureWritableFastElementsOp, OperationT_FastApiCallOp, OperationT_FindOrderedHashEntryOp,
    OperationT_Float64SameValueOp, OperationT_FloatBinopOp, OperationT_FloatIsOp, OperationT_FloatUnaryOp,
    OperationT_FrameConstantOp, OperationT_FrameStateOp, OperationT_GotoOp, OperationT_JSStackCheckOp,
    OperationT_LoadDataViewElementOp, OperationT_LoadDictionaryFieldOp, OperationT_LoadExternalPointerOp,
    OperationT_LoadFieldByIndexOp, OperationT_LoadMessageOp, OperationT_LoadOp, OperationT_LoadRootRegisterOp,
    OperationT_LoadStackArgumentOp, OperationT_LoadStackPointerOp, OperationT_LoadTrustedPointerOp,
    OperationT_LoadTypedElementOp, OperationT_MajorGCForCompilerTestingOp, OperationT_MakeTupleOp,
    OperationT_MaybeGrowFastElementsOp, OperationT_MemoryBarrierOp, OperationT_NewArgumentsElementsOp,
    OperationT_NewArrayOp, OperationT_NewConsStringOp, OperationT_ObjectIsNumericValueOp, OperationT_ObjectIsOp,
    OperationT_OsrValueOp, OperationT_OverflowCheckedBinopOp, OperationT_OverflowCheckedUnaryOp,
    OperationT_ParameterOp, OperationT_PendingLoopPhiOp, OperationT_PhiOp, OperationT_PrepareForLoopOp,
    OperationT_ProjectionOp, OperationT_RetainOp, OperationT_ReturnOp, OperationT_RttCanonOp,
    OperationT_RuntimeAbortOp, OperationT_SameValueOp, OperationT_SelectOp, OperationT_SetStackPointerOp,
    OperationT_ShiftOp, OperationT_Simd128BinopOp, OperationT_Simd128ExtractLaneOp, OperationT_Simd128ReplaceLaneOp,
    OperationT_Simd128ShiftOp, OperationT_Simd128SplatOp, OperationT_Simd128TernaryOp, OperationT_Simd128TestOp,
    OperationT_Simd128UnaryOp, OperationT_StackPointerGreaterThanOp, OperationT_StackSlotOp, OperationT_StaticAssertOp,
    OperationT_StoreDataViewElementOp, OperationT_StoreMessageOp, OperationT_StoreOp, OperationT_StoreTypedElementOp,
    OperationT_StringAtOp, OperationT_StringComparisonOp, OperationT_StringConcatOp,
    OperationT_StringFromCodePointAtOp, OperationT_StringIndexOfOp, OperationT_StringLengthOp,
    OperationT_StringLocaleCompareIntlOp, OperationT_StringOrOddballStrictEqualOp, OperationT_StringSubstringOp,
    OperationT_StringToCaseIntlOp, OperationT_SwitchOp, OperationT_TaggedBitcastOp, OperationT_TailCallOp,
    OperationT_TransitionAndStoreArrayElementOp, OperationT_TransitionElementsKindOp, OperationT_TrapIfOp,
    OperationT_TruncateJSPrimitiveToUntaggedOp, OperationT_TryChangeOp, OperationT_TypedArrayLengthOp,
    OperationT_UnreachableOp, OperationT_WeakCollectionGetOp, OperationT_Word32PairBinopOp,
    OperationT_WordBinopDeoptOnOverflowOp, OperationT_WordBinopOp, OperationT_WordUnaryOp, OperationT_b460,
    OperationT_ce60, OperationT_f9dd, Operation_IdentityMapper, OsrValueOp, OverflowCheckedBinopOp,
    OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp, OverflowCheckedUnaryOp_Kind, ParameterOp, PendingLoopPhiOp,
    PhiOp, PrepareForLoopOp, ProjectionOp, RetainOp, ReturnOp, RttCanonOp, RuntimeAbortOp, SameValueOp,
    SameValueOp_Mode, SelectOp, SelectOp_Implementation, SetContinuationPreservedEmbedderDataOp, SetStackPointerOp,
    ShiftOp, ShiftOp_Kind, Simd128BinopOp, Simd128BinopOp_Kind, Simd128ExtractLaneOp, Simd128ExtractLaneOp_Kind,
    Simd128ReplaceLaneOp, Simd128ReplaceLaneOp_Kind, Simd128ShiftOp, Simd128ShiftOp_Kind, Simd128SplatOp,
    Simd128SplatOp_Kind, Simd128TernaryOp, Simd128TernaryOp_Kind, Simd128TestOp, Simd128TestOp_Kind, Simd128UnaryOp,
    Simd128UnaryOp_Kind, StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp,
    StoreMessageOp, StoreOp, StoreTypedElementOp, StringAtOp, StringAtOp_Kind, StringComparisonOp,
    StringComparisonOp_Kind, StringConcatOp, StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp,
    StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp, StringSubstringOp, StringToCaseIntlOp,
    StringToCaseIntlOp_Kind, SwitchOp, TSCallDescriptor, TaggedBitcastOp, TaggedBitcastOp_Kind, TailCallOp,
    TransitionAndStoreArrayElementOp, TransitionAndStoreArrayElementOp_Kind, TransitionElementsKindOp,
    TransitionElementsKindOrCheckMapOp, TrapIfOp, TruncateJSPrimitiveToUntaggedOp,
    TruncateJSPrimitiveToUntaggedOp_InputAssumptions, TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOp_Kind, TypedArrayLengthOp, UnreachableOp,
    WeakCollectionGetOp, Word32PairBinopOp, Word32PairBinopOp_Kind, WordBinopDeoptOnOverflowOp,
    WordBinopDeoptOnOverflowOp_Kind, WordBinopOp, WordBinopOp_Kind, WordUnaryOp, WordUnaryOp_Kind,
    change_op_assumption, change_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer_52fc;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter_2e55, UniformReducerAdapter_9d63,
    UniformReducerAdapter_9d63_ReduceAbortCSADcheckContinuation, UniformReducerAdapter_9d63_ReduceAllocateContinuation,
    UniformReducerAdapter_9d63_ReduceArgumentsLengthContinuation,
    UniformReducerAdapter_9d63_ReduceAtomicRMWContinuation,
    UniformReducerAdapter_9d63_ReduceAtomicWord32PairContinuation,
    UniformReducerAdapter_9d63_ReduceBigIntBinopContinuation,
    UniformReducerAdapter_9d63_ReduceBigIntComparisonContinuation,
    UniformReducerAdapter_9d63_ReduceBigIntUnaryContinuation,
    UniformReducerAdapter_9d63_ReduceBitcastWord32PairToFloat64Continuation,
    UniformReducerAdapter_9d63_ReduceBranchContinuation, UniformReducerAdapter_9d63_ReduceCallContinuation,
    UniformReducerAdapter_9d63_ReduceCatchBlockBeginContinuation, UniformReducerAdapter_9d63_ReduceChangeContinuation,
    UniformReducerAdapter_9d63_ReduceChangeOrDeoptContinuation,
    UniformReducerAdapter_9d63_ReduceCheckEqualsInternalizedStringContinuation,
    UniformReducerAdapter_9d63_ReduceCheckHomomorphicContinuation,
    UniformReducerAdapter_9d63_ReduceCheckMapsContinuation,
    UniformReducerAdapter_9d63_ReduceCheckTurboshaftTypeOfContinuation,
    UniformReducerAdapter_9d63_ReduceCheckedClosureContinuation, UniformReducerAdapter_9d63_ReduceCommentContinuation,
    UniformReducerAdapter_9d63_ReduceCompareMapsContinuation, UniformReducerAdapter_9d63_ReduceComparisonContinuation,
    UniformReducerAdapter_9d63_ReduceConstantContinuation, UniformReducerAdapter_9d63_ReduceConvertContinuation,
    UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToObjectContinuation,
    UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation,
    UniformReducerAdapter_9d63_ReduceConvertUntaggedToJSPrimitiveContinuation,
    UniformReducerAdapter_9d63_ReduceConvertWordToSmiOrDeoptContinuation,
    UniformReducerAdapter_9d63_ReduceDebugBreakContinuation, UniformReducerAdapter_9d63_ReduceDeoptimizeContinuation,
    UniformReducerAdapter_9d63_ReduceDeoptimizeIfContinuation,
    UniformReducerAdapter_9d63_ReduceDoubleArrayMinMaxContinuation,
    UniformReducerAdapter_9d63_ReduceEnsureWritableFastElementsContinuation,
    UniformReducerAdapter_9d63_ReduceFastApiCallContinuation,
    UniformReducerAdapter_9d63_ReduceFindOrderedHashEntryContinuation,
    UniformReducerAdapter_9d63_ReduceFloat64SameValueContinuation,
    UniformReducerAdapter_9d63_ReduceFloatBinopContinuation, UniformReducerAdapter_9d63_ReduceFloatIsContinuation,
    UniformReducerAdapter_9d63_ReduceFloatUnaryContinuation,
    UniformReducerAdapter_9d63_ReduceFrameConstantContinuation,
    UniformReducerAdapter_9d63_ReduceFrameStateContinuation,
    UniformReducerAdapter_9d63_ReduceGetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_9d63_ReduceGotoContinuation, UniformReducerAdapter_9d63_ReduceJSStackCheckContinuation,
    UniformReducerAdapter_9d63_ReduceLoadContinuation,
    UniformReducerAdapter_9d63_ReduceLoadDataViewElementContinuation,
    UniformReducerAdapter_9d63_ReduceLoadDictionaryFieldContinuation,
    UniformReducerAdapter_9d63_ReduceLoadExternalPointerContinuation,
    UniformReducerAdapter_9d63_ReduceLoadFieldByIndexContinuation,
    UniformReducerAdapter_9d63_ReduceLoadMessageContinuation,
    UniformReducerAdapter_9d63_ReduceLoadRootRegisterContinuation,
    UniformReducerAdapter_9d63_ReduceLoadStackArgumentContinuation,
    UniformReducerAdapter_9d63_ReduceLoadStackPointerContinuation,
    UniformReducerAdapter_9d63_ReduceLoadTrustedPointerContinuation,
    UniformReducerAdapter_9d63_ReduceLoadTypedElementContinuation,
    UniformReducerAdapter_9d63_ReduceMajorGCForCompilerTestingContinuation,
    UniformReducerAdapter_9d63_ReduceMakeTupleContinuation,
    UniformReducerAdapter_9d63_ReduceMaybeGrowFastElementsContinuation,
    UniformReducerAdapter_9d63_ReduceMemoryBarrierContinuation,
    UniformReducerAdapter_9d63_ReduceNewArgumentsElementsContinuation,
    UniformReducerAdapter_9d63_ReduceNewArrayContinuation, UniformReducerAdapter_9d63_ReduceNewConsStringContinuation,
    UniformReducerAdapter_9d63_ReduceObjectIsContinuation,
    UniformReducerAdapter_9d63_ReduceObjectIsNumericValueContinuation,
    UniformReducerAdapter_9d63_ReduceOsrValueContinuation,
    UniformReducerAdapter_9d63_ReduceOverflowCheckedBinopContinuation,
    UniformReducerAdapter_9d63_ReduceOverflowCheckedUnaryContinuation,
    UniformReducerAdapter_9d63_ReduceParameterContinuation,
    UniformReducerAdapter_9d63_ReducePendingLoopPhiContinuation, UniformReducerAdapter_9d63_ReducePhiContinuation,
    UniformReducerAdapter_9d63_ReducePrepareForLoopContinuation,
    UniformReducerAdapter_9d63_ReduceProjectionContinuation, UniformReducerAdapter_9d63_ReduceRetainContinuation,
    UniformReducerAdapter_9d63_ReduceReturnContinuation, UniformReducerAdapter_9d63_ReduceRttCanonContinuation,
    UniformReducerAdapter_9d63_ReduceRuntimeAbortContinuation, UniformReducerAdapter_9d63_ReduceSameValueContinuation,
    UniformReducerAdapter_9d63_ReduceSelectContinuation,
    UniformReducerAdapter_9d63_ReduceSetContinuationPreservedEmbedderDataContinuation,
    UniformReducerAdapter_9d63_ReduceSetStackPointerContinuation, UniformReducerAdapter_9d63_ReduceShiftContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128BinopContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128ExtractLaneContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128ReplaceLaneContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128ShiftContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128SplatContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128TernaryContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128TestContinuation,
    UniformReducerAdapter_9d63_ReduceSimd128UnaryContinuation,
    UniformReducerAdapter_9d63_ReduceStackPointerGreaterThanContinuation,
    UniformReducerAdapter_9d63_ReduceStackSlotContinuation, UniformReducerAdapter_9d63_ReduceStaticAssertContinuation,
    UniformReducerAdapter_9d63_ReduceStoreContinuation,
    UniformReducerAdapter_9d63_ReduceStoreDataViewElementContinuation,
    UniformReducerAdapter_9d63_ReduceStoreMessageContinuation,
    UniformReducerAdapter_9d63_ReduceStoreTypedElementContinuation,
    UniformReducerAdapter_9d63_ReduceStringAtContinuation,
    UniformReducerAdapter_9d63_ReduceStringComparisonContinuation,
    UniformReducerAdapter_9d63_ReduceStringConcatContinuation,
    UniformReducerAdapter_9d63_ReduceStringFromCodePointAtContinuation,
    UniformReducerAdapter_9d63_ReduceStringIndexOfContinuation,
    UniformReducerAdapter_9d63_ReduceStringLengthContinuation,
    UniformReducerAdapter_9d63_ReduceStringLocaleCompareIntlContinuation,
    UniformReducerAdapter_9d63_ReduceStringOrOddballStrictEqualContinuation,
    UniformReducerAdapter_9d63_ReduceStringSubstringContinuation,
    UniformReducerAdapter_9d63_ReduceStringToCaseIntlContinuation, UniformReducerAdapter_9d63_ReduceSwitchContinuation,
    UniformReducerAdapter_9d63_ReduceTaggedBitcastContinuation, UniformReducerAdapter_9d63_ReduceTailCallContinuation,
    UniformReducerAdapter_9d63_ReduceTransitionAndStoreArrayElementContinuation,
    UniformReducerAdapter_9d63_ReduceTransitionElementsKindContinuation,
    UniformReducerAdapter_9d63_ReduceTransitionElementsKindOrCheckMapContinuation,
    UniformReducerAdapter_9d63_ReduceTrapIfContinuation,
    UniformReducerAdapter_9d63_ReduceTruncateJSPrimitiveToUntaggedContinuation,
    UniformReducerAdapter_9d63_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation,
    UniformReducerAdapter_9d63_ReduceTryChangeContinuation,
    UniformReducerAdapter_9d63_ReduceTypedArrayLengthContinuation,
    UniformReducerAdapter_9d63_ReduceUnreachableContinuation,
    UniformReducerAdapter_9d63_ReduceWeakCollectionGetContinuation,
    UniformReducerAdapter_9d63_ReduceWord32PairBinopContinuation,
    UniformReducerAdapter_9d63_ReduceWordBinopContinuation,
    UniformReducerAdapter_9d63_ReduceWordBinopDeoptOnOverflowContinuation,
    UniformReducerAdapter_9d63_ReduceWordUnaryContinuation,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::CheckMapsFlags;
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::handles::handles::{Handle_FeedbackCell, Handle_HeapObject};
use crate::src::handles::maybe_handles::MaybeHandle_Map;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;
use crate::src::zone::zone_containers::ZoneVector_MaybeRegisterRepresentation;

// This reducer adds explicit int64 -> int32 truncation operations. This is
// needed as Turbofan does not have an explicit truncation operation.
// TODO(12783): Once the Turboshaft graph is not created from Turbofan, this
// reducer can be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc {
    pub base: UniformReducerAdapter_9d63,
    pub inputs_rep_storage_: ZoneVector_MaybeRegisterRepresentation,
    pub storage_: SmallVector_usize_32,
}

impl ExplicitTruncationReducer_14fc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter_9d63::ctor(this as *mut UniformReducerAdapter_9d63);
        (*this).inputs_rep_storage_ =
            ZoneVector_MaybeRegisterRepresentation::new(Assembler_ee4f::phase_zone(Self::Asm(this)));
        SmallVector_usize_32::ctor(&raw mut (*this).storage_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SmallVector_usize_32::dtor(&raw mut (*this).storage_);
        UniformReducerAdapter_9d63::dtor(this as *mut UniformReducerAdapter_9d63);
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ee4f { (this as *mut u8).sub(32) as *mut Assembler_ee4f }

    #[inline]
    pub unsafe fn ReduceOperation_114_3316(this: *mut Self, args: V_String_) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_AbortCSADcheckOp_V_String_(&raw mut (*this).storage_, args);
        let reps = AbortCSADcheckOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_AbortCSADcheckOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceAbortCSADcheckContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String_(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_AbortCSADcheckOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_AbortCSADcheckOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_114_3316_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_184_fdf3(
        this: *mut Self,
        args: V_Word64,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_AllocateOp_1183(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = AllocateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_AllocateOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceAllocateContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_f2fa(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_AllocateOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_AllocateOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_184_fdf3_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_118_d63e(this: *mut Self, args: ArgumentsLengthOp_Kind, args_2: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ArgumentsLengthOp_Kind_i32(&raw mut (*this).storage_, args, args_2);
        let reps = ArgumentsLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ArgumentsLengthOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceArgumentsLengthContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_i32(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ArgumentsLengthOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_ArgumentsLengthOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_118_d63e_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_109_07db(
        this: *mut Self,
        args: V_Any,
        args_2: V_Word64,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_AtomicRMWOp_f41a(
            &raw mut (*this).storage_,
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
        let reps = AtomicRMWOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_AtomicRMWOp::inputs(operation as *mut OperationT_AtomicRMWOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceAtomicRMWContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Any_V_Word64_c00e(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        AtomicRMWOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_109_07db_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_110_a677(
        this: *mut Self,
        args: V_Word64,
        args_2: OptionalV_Word64,
        args_3: OptionalV_Word32,
        args_4: OptionalV_Word32,
        args_5: OptionalV_Word32,
        args_6: OptionalV_Word32,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_1ee2(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
        );
        let reps = AtomicWord32PairOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_AtomicWord32PairOp::inputs(operation as *mut OperationT_AtomicWord32PairOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceAtomicWord32PairContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_1556(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        AtomicWord32PairOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_110_a677_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_119_79a1(
        this: *mut Self,
        args: V_BigInt,
        args_2: V_BigInt,
        args_3: V_EagerFrameState,
        args_4: BigIntBinopOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_BigIntBinopOp_b646(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = BigIntBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_BigIntBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceBigIntBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_BigInt_70e6(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_BigIntBinopOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_BigIntBinopOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_119_79a1_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_120_053d(
        this: *mut Self,
        args: V_BigInt,
        args_2: V_BigInt,
        args_3: BigIntComparisonOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_6d09(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = BigIntComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_BigIntComparisonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceBigIntComparisonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_BigInt_V_BigInt_Kind(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_BigIntComparisonOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_BigIntComparisonOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_120_053d_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_121_52b5(this: *mut Self, args: V_BigInt, args_2: BigIntUnaryOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_BigIntUnaryOp_V_BigInt_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = BigIntUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_BigIntUnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceBigIntUnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_BigInt_Kind(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_BigIntUnaryOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_BigIntUnaryOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_121_52b5_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_78_09fb(this: *mut Self, args: V_Word32, args_2: V_Word32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e537(&raw mut (*this).storage_, args, args_2);
        let reps = BitcastWord32PairToFloat64Op::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_BitcastWord32PairToFloat64Op::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceBitcastWord32PairToFloat64Continuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_V_Word32(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_BitcastWord32PairToFloat64Op::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_BitcastWord32PairToFloat64Op,
            ExplicitTruncationReducer_14fc_ReduceOperation_78_09fb_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_5_e5cc(
        this: *mut Self,
        args: V_Word32,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_BranchOp_c239(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = BranchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_BranchOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceBranchContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_e99f(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_BranchOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_BranchOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_5_e5cc_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_102_31cc(
        this: *mut Self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_const_OpIndex,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CallOp_0adb(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = CallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CallOp::inputs(operation as *mut OperationT_CallOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCallContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_CallTarget_9ddb(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        CallOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_102_31cc_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_103_dac3(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CatchBlockBeginOp(&raw mut (*this).storage_);
        let reps = CatchBlockBeginOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CatchBlockBeginOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCatchBlockBeginContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce()
            .base;
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_CatchBlockBeginOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_CatchBlockBeginOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_103_dac3_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_3d74(
        this: *mut Self,
        args: V_Float32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_ea7c(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float32_Kind_3280(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_56d4a(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_3d74_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_db1b(
        this: *mut Self,
        args: V_Float32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_c7b6(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float32_Kind_fe03(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_963c9(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_db1b_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_b4b2(
        this: *mut Self,
        args: V_Float64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_b1c7(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float64_Kind_1b75(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f76b4(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_b4b2_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_3e2a(
        this: *mut Self,
        args: V_Float64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_6f40(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float64_Kind_6aa1(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_daf67(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_3e2a_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_2f82(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_1cbb(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_Kind_d33f(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_ec314(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_2f82_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_da5f(
        this: *mut Self,
        args: V_Word32,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_8478(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_Kind_b171(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_ac4e0(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_da5f_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_6994(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_744f(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_Kind_971e(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_e1768(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_6994_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_76_74f6(
        this: *mut Self,
        args: V_Word64,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ChangeOp_d1d0(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_Kind_6b60(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ChangeOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_9d630(operation as *const FixedArityOperationT_1_ChangeOp, ExplicitTruncationReducer_14fc_ReduceOperation_76_74f6_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_133_51e1(
        this: *mut Self,
        args: V_Untagged,
        args_2: V_EagerFrameState,
        args_3: ChangeOrDeoptOp_Kind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_ChangeOrDeoptOp_8a11(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ChangeOrDeoptOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceChangeOrDeoptContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Untagged_64b2(args, args_2, args_3, args_4, args_5)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ChangeOrDeoptOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_ChangeOrDeoptOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_133_51e1_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_124_a671(
        this: *mut Self,
        args: V_Object,
        args_2: V_Object,
        args_3: V_EagerFrameState,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_17d9(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = CheckEqualsInternalizedStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CheckEqualsInternalizedStringOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCheckEqualsInternalizedStringContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_49b8(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_487d::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_487d,
            ExplicitTruncationReducer_14fc_ReduceOperation_124_a671_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_125_62ae(
        this: *mut Self,
        args: V_HeapObject,
        args_2: V_EagerFrameState,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_5b57(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = CheckHomomorphicOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CheckHomomorphicOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCheckHomomorphicContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_HeapObject_cb16(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_CheckHomomorphicOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_CheckHomomorphicOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_125_62ae_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_126_d9ee(
        this: *mut Self,
        args: V_HeapObject,
        args_2: V_EagerFrameState,
        args_3: OptionalV_Map,
        args_4: ZoneCompactSet_MapRef,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_CheckMapsOp_ccb6(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = CheckMapsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CheckMapsOp::inputs(operation as *mut OperationT_CheckMapsOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCheckMapsContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_HeapObject_857a(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        CheckMapsOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_126_d9ee_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_175_7f0c(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_be1f(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = CheckTurboshaftTypeOfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CheckTurboshaftTypeOfOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCheckTurboshaftTypeOfContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_14b7(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_CheckTurboshaftTypeOfOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_CheckTurboshaftTypeOfOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_175_7f0c_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_122_bf39(
        this: *mut Self,
        args: V_Object,
        args_2: V_EagerFrameState,
        args_3: Handle_FeedbackCell,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CheckedClosureOp_faee(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = CheckedClosureOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CheckedClosureOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCheckedClosureContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_14be(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_CheckedClosureOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_CheckedClosureOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_122_bf39_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_112_2813(this: *mut Self, args: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CommentOp_const_i8_ptr(&raw mut (*this).storage_, args);
        let reps = CommentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CommentOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCommentContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_const_i8_ptr(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_CommentOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_CommentOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_112_2813_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_127_c6df(
        this: *mut Self,
        args: V_HeapObject,
        args_2: OptionalV_Map,
        args_3: ZoneCompactSet_MapRef,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CompareMapsOp_acaa(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = CompareMapsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_CompareMapsOp::inputs(operation as *mut OperationT_CompareMapsOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceCompareMapsContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_HeapObject_edbc(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        CompareMapsOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_127_c6df_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_6e30(
        this: *mut Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ComparisonOp_a2aa(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ComparisonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_OpIndex_ba1b(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ComparisonOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_adb23(operation as *const FixedArityOperationT_2_ComparisonOp, ExplicitTruncationReducer_14fc_ReduceOperation_75_6e30_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_7c8c(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ComparisonOp_0699(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ComparisonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float32_b9fa(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ComparisonOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_c0a7c(operation as *const FixedArityOperationT_2_ComparisonOp, ExplicitTruncationReducer_14fc_ReduceOperation_75_7c8c_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_20e4(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ComparisonOp_45dd(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ComparisonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float64_6902(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ComparisonOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_38835(operation as *const FixedArityOperationT_2_ComparisonOp, ExplicitTruncationReducer_14fc_ReduceOperation_75_20e4_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_1735(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ComparisonOp_ffd7(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ComparisonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_f21e(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ComparisonOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_6d033(operation as *const FixedArityOperationT_2_ComparisonOp, ExplicitTruncationReducer_14fc_ReduceOperation_75_1735_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_75_62e4(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ComparisonOp_b192(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ComparisonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_6648(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ComparisonOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_676f6(operation as *const FixedArityOperationT_2_ComparisonOp, ExplicitTruncationReducer_14fc_ReduceOperation_75_62e4_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_6dfc(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_usize(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_usize(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ConstantOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_173b0(operation as *const FixedArityOperationT_0_ConstantOp, ExplicitTruncationReducer_14fc_ReduceOperation_82_6dfc_Lambda { this_: this }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_efd1(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ExternalReference,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_7b60(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_ExternalReference(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ConstantOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_4e179(operation as *const FixedArityOperationT_0_ConstantOp, ExplicitTruncationReducer_14fc_ReduceOperation_82_efd1_Lambda { this_: this }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_e37d(this: *mut Self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_Float32(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_Float32(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ConstantOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_fa0f7(operation as *const FixedArityOperationT_0_ConstantOp, ExplicitTruncationReducer_14fc_ReduceOperation_82_e37d_Lambda { this_: this }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_c6d0(this: *mut Self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_Float64(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_Float64(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ConstantOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_e15da(operation as *const FixedArityOperationT_0_ConstantOp, ExplicitTruncationReducer_14fc_ReduceOperation_82_c6d0_Lambda { this_: this }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_1a8d(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Handle_HeapObject,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_c8bb(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_Handle_HeapObject(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ConstantOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_89ce3(operation as *const FixedArityOperationT_0_ConstantOp, ExplicitTruncationReducer_14fc_ReduceOperation_82_1a8d_Lambda { this_: this }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_f699(this: *mut Self, args: ConstantOp_Kind, args_2: Tagged_Smi) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_Tagged_Smi(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_Tagged_Smi(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ConstantOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_46a6c(operation as *const FixedArityOperationT_0_ConstantOp, ExplicitTruncationReducer_14fc_ReduceOperation_82_f699_Lambda { this_: this }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_c18d(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: ConstantOp_Storage,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_Storage(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind_Storage(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ConstantOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_032ba(operation as *const FixedArityOperationT_0_ConstantOp, ExplicitTruncationReducer_14fc_ReduceOperation_82_c18d_Lambda { this_: this }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_134_e5b6(
        this: *mut Self,
        args: V_Object,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConvertOp_V_Object_Kind_Kind(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ConvertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConvertOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConvertContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_Kind_Kind(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ConvertOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_ConvertOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_134_e5b6_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_135_d366(
        this: *mut Self,
        args: V_JSPrimitive,
        args_2: V_Context,
        args_3: V_JSGlobalProxy,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ef3f(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ConvertJSPrimitiveToObjectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConvertJSPrimitiveToObjectOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToObjectContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSPrimitive_c442(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_ConvertJSPrimitiveToObjectOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_ConvertJSPrimitiveToObjectOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_135_d366_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_136_1771(
        this: *mut Self,
        args: V_JSPrimitive,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_57bb(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ConvertJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConvertJSPrimitiveToUntaggedOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSPrimitive_1a40(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ConvertJSPrimitiveToUntaggedOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_ConvertJSPrimitiveToUntaggedOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_136_1771_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_137_8041(
        this: *mut Self,
        args: V_Object,
        args_2: V_EagerFrameState,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_13bd(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = ConvertJSPrimitiveToUntaggedOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_83b8::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_d949(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_951e::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_951e,
            ExplicitTruncationReducer_14fc_ReduceOperation_137_8041_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_138_a909(
        this: *mut Self,
        args: V_Untagged,
        args_2: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_d2bb(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ConvertUntaggedToJSPrimitiveOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConvertUntaggedToJSPrimitiveOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Untagged_2262(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ConvertUntaggedToJSPrimitiveOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_ConvertUntaggedToJSPrimitiveOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_138_a909_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_139_19de(
        this: *mut Self,
        args: V_Word,
        args_2: V_EagerFrameState,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e9e2(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ConvertWordToSmiOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ConvertWordToSmiOrDeoptOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceConvertWordToSmiOrDeoptContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word_5335(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ConvertWordToSmiOrDeoptOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_ConvertWordToSmiOrDeoptOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_139_19de_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_107_ReduceDebugBreakContinuation(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_DebugBreakOp(&raw mut (*this).storage_);
        let reps = DebugBreakOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_DebugBreakOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceDebugBreakContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_DebugBreakOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_DebugBreakOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_107_ReduceDebugBreakContinuation_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_7_1be4(
        this: *mut Self,
        args: V_EagerFrameState,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_DeoptimizeOp_e73a(&raw mut (*this).storage_, args, args_2);
        let reps = DeoptimizeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_DeoptimizeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceDeoptimizeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_4a12(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_DeoptimizeOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_DeoptimizeOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_7_1be4_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_93_a8c3(
        this: *mut Self,
        args: V_Word32,
        args_2: V_EagerFrameState,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_DeoptimizeIfOp_976d(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = DeoptimizeIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_DeoptimizeIfOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceDeoptimizeIfContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_f548(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_DeoptimizeIfOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_DeoptimizeIfOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_93_a8c3_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_142_4bce(
        this: *mut Self,
        args: V_JSArray,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_205f(&raw mut (*this).storage_, args, args_2);
        let reps = DoubleArrayMinMaxOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_DoubleArrayMinMaxOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceDoubleArrayMinMaxContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSArray_Kind(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_DoubleArrayMinMaxOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_DoubleArrayMinMaxOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_142_4bce_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_143_7fed(this: *mut Self, args: V_Object, args_2: V_Object) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_9623(&raw mut (*this).storage_, args, args_2);
        let reps = EnsureWritableFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_EnsureWritableFastElementsOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceEnsureWritableFastElementsContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_V_Object(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_EnsureWritableFastElementsOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_EnsureWritableFastElementsOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_143_7fed_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_144_1a38(
        this: *mut Self,
        args: V_LazyFrameState,
        args_2: V_Object,
        args_3: V_Context,
        args_4: Vector_const_OpIndex,
        args_5: *const FastApiCallParameters,
        args_6: Vector_const_RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_FastApiCallOp_233e(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = FastApiCallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FastApiCallOp::inputs(operation as *mut OperationT_FastApiCallOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFastApiCallContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_LazyFrameState_38c7(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FastApiCallOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_144_1a38_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_145_2806(
        this: *mut Self,
        args: V_Object,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_b381(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FindOrderedHashEntryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FindOrderedHashEntryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFindOrderedHashEntryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_OpIndex_Kind(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_FindOrderedHashEntryOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_FindOrderedHashEntryOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_145_2806_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_131_4d06(this: *mut Self, args: V_Float64, args_2: V_Float64) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_622b(&raw mut (*this).storage_, args, args_2);
        let reps = Float64SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Float64SameValueOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFloat64SameValueContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float64_V_Float64(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_Float64SameValueOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_Float64SameValueOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_131_4d06_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_65_db70(
        this: *mut Self,
        args: V_Float32,
        args_2: V_Float32,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FloatBinopOp_b9a8(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = FloatBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FloatBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFloatBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float32_8ea7(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_FloatBinopOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_6e6bf(operation as *const FixedArityOperationT_2_FloatBinopOp, ExplicitTruncationReducer_14fc_ReduceOperation_65_db70_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_65_22c5(
        this: *mut Self,
        args: V_Float64,
        args_2: V_Float64,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FloatBinopOp_6529(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = FloatBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FloatBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFloatBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float64_f300(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_FloatBinopOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_da991(operation as *const FixedArityOperationT_2_FloatBinopOp, ExplicitTruncationReducer_14fc_ReduceOperation_65_22c5_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_128_330d(
        this: *mut Self,
        args: V_Float,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FloatIsOp_6e65(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FloatIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FloatIsOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFloatIsContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float_3aa8(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_FloatIsOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_FloatIsOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_128_330d_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_73_afeb(
        this: *mut Self,
        args: V_Float32,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FloatUnaryOp_a7c1(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FloatUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FloatUnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFloatUnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float32_Kind_0197(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_FloatUnaryOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_3c07a(operation as *const FixedArityOperationT_1_FloatUnaryOp, ExplicitTruncationReducer_14fc_ReduceOperation_73_afeb_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_73_f532(
        this: *mut Self,
        args: V_Float64,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FloatUnaryOp_6a32(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FloatUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FloatUnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFloatUnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float64_Kind_c0af(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_FloatUnaryOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_958a2(operation as *const FixedArityOperationT_1_FloatUnaryOp, ExplicitTruncationReducer_14fc_ReduceOperation_73_f532_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_92_c2bb(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FrameConstantOp_Kind(&raw mut (*this).storage_, args);
        let reps = FrameConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FrameConstantOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFrameConstantContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Kind(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_FrameConstantOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_FrameConstantOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_92_c2bb_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_101_f446(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FrameStateOp_de82(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FrameStateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_FrameStateOp::inputs(operation as *mut OperationT_FrameStateOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceFrameStateContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_02c1(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FrameStateOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_101_f446_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_116_0c5c(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_b538(&raw mut (*this).storage_);
        let reps = GetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_b460::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_d8d6::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_d8d6,
            ExplicitTruncationReducer_14fc_ReduceOperation_116_0c5c_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_1_6639(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_GotoOp_Block_ptr_bool(&raw mut (*this).storage_, args, args_2);
        let reps = GotoOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_GotoOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceGotoContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Block_ptr_bool(args, args_2)
            .base;
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_GotoOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_GotoOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_1_6639_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_186_71e6(
        this: *mut Self,
        args: V_Context,
        args_2: OptionalV_LazyFrameState,
        args_3: JSStackCheckOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_JSStackCheckOp_adf9(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = JSStackCheckOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_JSStackCheckOp::inputs(operation as *mut OperationT_JSStackCheckOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceJSStackCheckContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Context_4ce7(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        JSStackCheckOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_186_71e6_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_84_6cc6(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_LoadOp_OpIndex_ef9d(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
        let reps = LoadOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadOp::inputs(operation as *mut OperationT_LoadOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_1168(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        LoadOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_84_6cc6_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_147_cfbe(
        this: *mut Self,
        args: V_Object,
        args_2: V_Word64,
        args_3: V_Word64,
        args_4: V_Word32,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_3f87(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = LoadDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadDataViewElementOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadDataViewElementContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_de76(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_4_LoadDataViewElementOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_4_LoadDataViewElementOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_147_cfbe_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_183_22ac(
        this: *mut Self,
        args: V_JSReceiver,
        args_2: V_Object,
        args_3: V_Context,
        args_4: V_LazyFrameState,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_af33(
            &raw mut (*this).storage_,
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
        let reps = LoadDictionaryFieldOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadDictionaryFieldOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadDictionaryFieldContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSReceiver_d628(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_4_LoadDictionaryFieldOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_4_LoadDictionaryFieldOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_183_22ac_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_187_850f(this: *mut Self, args: V_Word32, args_2: ExternalPointerTag) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_f2cf(&raw mut (*this).storage_, args, args_2);
        let reps = LoadExternalPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadExternalPointerOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadExternalPointerContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_ExternalPointerTag(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_LoadExternalPointerOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_LoadExternalPointerOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_187_850f_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_148_8f49(this: *mut Self, args: V_Object, args_2: V_Word32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_cd7a(&raw mut (*this).storage_, args, args_2);
        let reps = LoadFieldByIndexOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadFieldByIndexOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadFieldByIndexContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_V_Word32(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_LoadFieldByIndexOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_LoadFieldByIndexOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_148_8f49_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_149_d44c(this: *mut Self, args: V_Word64) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_LoadMessageOp_V_Word64(&raw mut (*this).storage_, args);
        let reps = LoadMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadMessageOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadMessageContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_LoadMessageOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_LoadMessageOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_149_d44c_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_83_ff42(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_LoadRootRegisterOp(&raw mut (*this).storage_);
        let reps = LoadRootRegisterOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadRootRegisterOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadRootRegisterContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_LoadRootRegisterOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_LoadRootRegisterOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_83_ff42_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_150_1f64(this: *mut Self, args: V_Object, args_2: V_Word64) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_65b1(&raw mut (*this).storage_, args, args_2);
        let reps = LoadStackArgumentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadStackArgumentOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadStackArgumentContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_V_Word64(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_LoadStackArgumentOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_LoadStackArgumentOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_150_1f64_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_95_b155(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_LoadStackPointerOp(&raw mut (*this).storage_);
        let reps = LoadStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadStackPointerOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadStackPointerContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_LoadStackPointerOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_LoadStackPointerOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_95_b155_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_85_3697(
        this: *mut Self,
        args: V_HeapObject,
        args_2: V_Word64,
        args_3: LoadOp_Kind,
        args_4: TrustedPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_3a4f(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = LoadTrustedPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadTrustedPointerOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadTrustedPointerContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_HeapObject_9ec3(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_LoadTrustedPointerOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_LoadTrustedPointerOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_85_3697_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_151_436e(
        this: *mut Self,
        args: OpIndex,
        args_2: V_Object,
        args_3: V_Word64,
        args_4: V_Word64,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_a2bc(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = LoadTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_LoadTypedElementOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceLoadTypedElementContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_V_Object_0400(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_4_LoadTypedElementOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_4_LoadTypedElementOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_151_436e_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_185_bd9b(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_MajorGCForCompilerTestingOp(&raw mut (*this).storage_);
        let reps = MajorGCForCompilerTestingOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_MajorGCForCompilerTestingOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceMajorGCForCompilerTestingContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_MajorGCForCompilerTestingOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_MajorGCForCompilerTestingOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_185_bd9b_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_105_da76(this: *mut Self, args: Vector_const_V_Any) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_MakeTupleOp_Vector_const_V_Any(&raw mut (*this).storage_, args);
        let reps = MakeTupleOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_MakeTupleOp::inputs(operation as *mut OperationT_MakeTupleOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceMakeTupleContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_Vector_const_V_Any(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        MakeTupleOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_105_da76_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_155_3738(
        this: *mut Self,
        args: V_Object,
        args_2: V_Object,
        args_3: V_Word32,
        args_4: V_Word32,
        args_5: V_EagerFrameState,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_8661(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = MaybeGrowFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_MaybeGrowFastElementsOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceMaybeGrowFastElementsContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_4caf(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_5_MaybeGrowFastElementsOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_5_MaybeGrowFastElementsOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_155_3738_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_111_143f(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_MemoryBarrierOp_372a(&raw mut (*this).storage_, args);
        let reps = MemoryBarrierOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_MemoryBarrierOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceMemoryBarrierContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_AtomicMemoryOrder(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_MemoryBarrierOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_MemoryBarrierOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_111_143f_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_156_48f0(
        this: *mut Self,
        args: V_Smi,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_febc(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = NewArgumentsElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_NewArgumentsElementsOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceNewArgumentsElementsContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Smi_CreateArgumentsType_i32(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_NewArgumentsElementsOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_NewArgumentsElementsOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_156_48f0_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_157_3e54(
        this: *mut Self,
        args: V_Word64,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_NewArrayOp_d312(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = NewArrayOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_NewArrayOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceNewArrayContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_Kind_AllocationType(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_NewArrayOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_NewArrayOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_157_3e54_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_170_5236(
        this: *mut Self,
        args: V_Word32,
        args_2: V_String_,
        args_3: V_String_,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_NewConsStringOp_1f10(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = NewConsStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_NewConsStringOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceNewConsStringContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_V_String__V_String_(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_NewConsStringOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_NewConsStringOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_170_5236_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_129_0284(
        this: *mut Self,
        args: V_Object,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ObjectIsOp_c965(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ObjectIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ObjectIsOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceObjectIsContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_Kind_InputAssumptions(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ObjectIsOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_ObjectIsOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_129_0284_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_130_d390(
        this: *mut Self,
        args: V_Object,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_60ad(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ObjectIsNumericValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ObjectIsNumericValueOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceObjectIsNumericValueContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_97a5(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ObjectIsNumericValueOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_ObjectIsNumericValueOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_130_d390_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_89_8e27(this: *mut Self, args: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_OsrValueOp_i32(&raw mut (*this).storage_, args);
        let reps = OsrValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_OsrValueOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceOsrValueContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_i32(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_OsrValueOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_OsrValueOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_89_8e27_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_70_7827(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_69f7(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = OverflowCheckedBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_OverflowCheckedBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceOverflowCheckedBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_951f(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_OverflowCheckedBinopOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_4b385(operation as *const FixedArityOperationT_2_OverflowCheckedBinopOp, ExplicitTruncationReducer_14fc_ReduceOperation_70_7827_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_70_bf11(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_0a4d(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = OverflowCheckedBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_OverflowCheckedBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceOverflowCheckedBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_e081(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_OverflowCheckedBinopOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_dc4fe(operation as *const FixedArityOperationT_2_OverflowCheckedBinopOp, ExplicitTruncationReducer_14fc_ReduceOperation_70_bf11_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_72_7c24(
        this: *mut Self,
        args: V_Word32,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_803e(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = OverflowCheckedUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_OverflowCheckedUnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceOverflowCheckedUnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_Kind_WordRepresentation(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_OverflowCheckedUnaryOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_9b1d7(operation as *const FixedArityOperationT_1_OverflowCheckedUnaryOp, ExplicitTruncationReducer_14fc_ReduceOperation_72_7c24_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_72_0cc8(
        this: *mut Self,
        args: V_Word64,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_60c0(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = OverflowCheckedUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_OverflowCheckedUnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceOverflowCheckedUnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_Kind_WordRepresentation(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_OverflowCheckedUnaryOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_00440(operation as *const FixedArityOperationT_1_OverflowCheckedUnaryOp, ExplicitTruncationReducer_14fc_ReduceOperation_72_0cc8_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_88_68dd(
        this: *mut Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ParameterOp_i32_d238(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ParameterOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ParameterOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceParameterContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_i32_034e(args, args_2, args_3);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_ParameterOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_ParameterOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_88_68dd_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_81_1f86(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_PendingLoopPhiOp_c24f(&raw mut (*this).storage_, args, args_2);
        let reps = PendingLoopPhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_PendingLoopPhiOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReducePendingLoopPhiContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_RegisterRepresentation(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_PendingLoopPhiOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_PendingLoopPhiOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_81_1f86_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_100_fd17(
        this: *mut Self,
        args: Vector_const_OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_PhiOp_0e1b(&raw mut (*this).storage_, args, args_2);
        let reps = PhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_PhiOp::inputs(operation as *mut OperationT_PhiOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReducePhiContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_5545(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        PhiOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_100_fd17_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_177_363a(
        this: *mut Self,
        args: V_EagerFrameState,
        args_2: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_PrepareForLoopOp_49dc(&raw mut (*this).storage_, args, args_2);
        let reps = PrepareForLoopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_PrepareForLoopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReducePrepareForLoopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_EagerFrameState_FeedbackSource(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_PrepareForLoopOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_PrepareForLoopOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_177_363a_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_106_8ae0(
        this: *mut Self,
        args: V_Any,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ProjectionOp_038f(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ProjectionOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ProjectionOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceProjectionContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Any_u16_RegisterRepresentation(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_ProjectionOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_ProjectionOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_106_8ae0_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_87_d073(this: *mut Self, args: V_Object) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_RetainOp_V_Object(&raw mut (*this).storage_, args);
        let reps = RetainOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_RetainOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceRetainContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_RetainOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_RetainOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_87_d073_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_4_8dd2(this: *mut Self, args: V_Word32, args_2: Vector_const_OpIndex) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ReturnOp_08ff(&raw mut (*this).storage_, args, args_2);
        let reps = ReturnOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ReturnOp::inputs(operation as *mut OperationT_ReturnOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceReturnContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_Vector_const_OpIndex(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        ReturnOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_4_8dd2_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_18_9dd6(this: *mut Self, args: V_FixedArray, args_2: ModuleTypeIndex) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_RttCanonOp_e8bd(&raw mut (*this).storage_, args, args_2);
        let reps = RttCanonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_RttCanonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceRttCanonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_FixedArray_ModuleTypeIndex(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_RttCanonOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_RttCanonOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_18_9dd6_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_158_27de(this: *mut Self, args: AbortReason) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_RuntimeAbortOp_AbortReason(&raw mut (*this).storage_, args);
        let reps = RuntimeAbortOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_RuntimeAbortOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceRuntimeAbortContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_AbortReason(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_RuntimeAbortOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_RuntimeAbortOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_158_27de_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_132_066b(
        this: *mut Self,
        args: V_Object,
        args_2: V_Object,
        args_3: SameValueOp_Mode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SameValueOp_c1b4(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SameValueOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSameValueContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_V_Object_Mode(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_SameValueOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_SameValueOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_132_066b_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_80_c3d5(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Undefined,
        args_3: V_Object,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_SelectOp_4ffd(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SelectOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_ac76(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_SelectOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_93070(operation as *const FixedArityOperationT_3_SelectOp, ExplicitTruncationReducer_14fc_ReduceOperation_80_c3d5_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_80_a4e2(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Any,
        args_3: V_Any,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_SelectOp_3491(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SelectOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_V_Any_28c5(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_SelectOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_24b40(operation as *const FixedArityOperationT_3_SelectOp, ExplicitTruncationReducer_14fc_ReduceOperation_80_a4e2_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_80_e8ec(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Float32,
        args_3: V_Float32,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_SelectOp_488f(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SelectOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_2f05(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_SelectOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b6ecd(operation as *const FixedArityOperationT_3_SelectOp, ExplicitTruncationReducer_14fc_ReduceOperation_80_e8ec_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_80_2c29(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: V_Word32,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_SelectOp_2c67(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SelectOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_8c92(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_SelectOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a436b(operation as *const FixedArityOperationT_3_SelectOp, ExplicitTruncationReducer_14fc_ReduceOperation_80_2c29_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_80_3c6e(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word64,
        args_3: V_Word64,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_SelectOp_0cf4(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SelectOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_8542(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_SelectOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_bb219(operation as *const FixedArityOperationT_3_SelectOp, ExplicitTruncationReducer_14fc_ReduceOperation_80_3c6e_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_117_7247(this: *mut Self, args: V_Object) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_bd7f(&raw mut (*this).storage_, args);
        let reps = SetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ce60::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_a297::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_a297,
            ExplicitTruncationReducer_14fc_ReduceOperation_117_7247_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_96_5081(this: *mut Self, args: V_Word64) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SetStackPointerOp_V_Word64(&raw mut (*this).storage_, args);
        let reps = SetStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SetStackPointerOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSetStackPointerContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_SetStackPointerOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_SetStackPointerOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_96_5081_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_305a(
        this: *mut Self,
        args: V_Word,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ShiftOp_V_Word_d2fd(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ShiftOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceShiftContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word_V_Word32_72c9(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ShiftOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b0ef2(operation as *const FixedArityOperationT_2_ShiftOp, ExplicitTruncationReducer_14fc_ReduceOperation_74_305a_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_479a(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ShiftOp_V_Word32_d7ff(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ShiftOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceShiftContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_24e8(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ShiftOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_932e1(operation as *const FixedArityOperationT_2_ShiftOp, ExplicitTruncationReducer_14fc_ReduceOperation_74_479a_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_cdea(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word32,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ShiftOp_V_Word64_1878(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_ShiftOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceShiftContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_a3c1(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_ShiftOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_d0629(operation as *const FixedArityOperationT_2_ShiftOp, ExplicitTruncationReducer_14fc_ReduceOperation_74_cdea_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_38_3905(
        this: *mut Self,
        args: V_Simd128,
        args_2: V_Simd128,
        args_3: Simd128BinopOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128BinopOp_fdc3(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = Simd128BinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128BinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128BinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Simd128_V_Simd128_Kind(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_Simd128BinopOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_Simd128BinopOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_38_3905_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_45_4112(
        this: *mut Self,
        args: V_Simd128,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_b11a(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = Simd128ExtractLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128ExtractLaneOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128ExtractLaneContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Simd128_Kind_u8(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_Simd128ExtractLaneOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_Simd128ExtractLaneOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_45_4112_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_46_b532(
        this: *mut Self,
        args: V_Simd128,
        args_2: V_Any,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_6102(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = Simd128ReplaceLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128ReplaceLaneOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128ReplaceLaneContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Simd128_V_Any_Kind_u8(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_Simd128ReplaceLaneOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_Simd128ReplaceLaneOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_46_b532_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_41_ddf5(
        this: *mut Self,
        args: V_Simd128,
        args_2: V_Word32,
        args_3: Simd128ShiftOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128ShiftOp_49fd(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = Simd128ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128ShiftOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128ShiftContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Simd128_V_Word32_Kind(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_Simd128ShiftOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_Simd128ShiftOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_41_ddf5_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_43_7e03(this: *mut Self, args: V_Any, args_2: Simd128SplatOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128SplatOp_V_Any_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = Simd128SplatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128SplatOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128SplatContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Any_Kind(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_Simd128SplatOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_Simd128SplatOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_43_7e03_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_44_1d43(
        this: *mut Self,
        args: V_Simd128,
        args_2: V_Simd128,
        args_3: V_Simd128,
        args_4: Simd128TernaryOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128TernaryOp_14a6(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = Simd128TernaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128TernaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128TernaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Simd128_44f5(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_Simd128TernaryOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_Simd128TernaryOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_44_1d43_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_42_93ac(this: *mut Self, args: V_Simd128, args_2: Simd128TestOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128TestOp_V_Simd128_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = Simd128TestOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128TestOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128TestContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Simd128_Kind(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_Simd128TestOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_Simd128TestOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_42_93ac_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_39_cd5e(this: *mut Self, args: V_Simd128, args_2: Simd128UnaryOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128UnaryOp_V_Simd128_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = Simd128UnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_Simd128UnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSimd128UnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Simd128_Kind(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_Simd128UnaryOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_Simd128UnaryOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_39_cd5e_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_90_82c1(this: *mut Self, args: V_Word64, args_2: StackCheckKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e086(&raw mut (*this).storage_, args, args_2);
        let reps = StackPointerGreaterThanOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StackPointerGreaterThanOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStackPointerGreaterThanContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_StackCheckKind(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_StackPointerGreaterThanOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_StackPointerGreaterThanOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_90_82c1_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_91_73ad(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StackSlotOp_i32_i32_bool(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StackSlotOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StackSlotOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStackSlotContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_i32_i32_bool(args, args_2, args_3);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_StackSlotOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_StackSlotOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_91_73ad_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_159_6e24(this: *mut Self, args: V_Word32, args_2: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StaticAssertOp_dcd2(&raw mut (*this).storage_, args, args_2);
        let reps = StaticAssertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StaticAssertOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStaticAssertContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_const_i8_ptr(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_StaticAssertOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_StaticAssertOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_159_6e24_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_86_85ce(
        this: *mut Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_AtomicMemoryOrder,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StoreOp_OpIndex_a619(
            &raw mut (*this).storage_,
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
        let reps = StoreOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StoreOp::inputs(operation as *mut OperationT_StoreOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStoreContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_ddf6(
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        StoreOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_86_85ce_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_152_f0a7(
        this: *mut Self,
        args: V_Object,
        args_2: V_Word64,
        args_3: V_Word64,
        args_4: OpIndex,
        args_5: V_Word32,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_a736(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = StoreDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StoreDataViewElementOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStoreDataViewElementContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Object_0cdc(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_5_StoreDataViewElementOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_5_StoreDataViewElementOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_152_f0a7_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_153_51a8(this: *mut Self, args: V_Word64, args_2: V_Object) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StoreMessageOp_V_Word64_V_Object(&raw mut (*this).storage_, args, args_2);
        let reps = StoreMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StoreMessageOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStoreMessageContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_V_Object(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_StoreMessageOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_StoreMessageOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_153_51a8_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_154_0094(
        this: *mut Self,
        args: OpIndex,
        args_2: V_Object,
        args_3: V_Word64,
        args_4: V_Word64,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e653(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = StoreTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StoreTypedElementOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStoreTypedElementContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_V_Object_f84e(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_5_StoreTypedElementOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_5_StoreTypedElementOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_154_0094_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_160_5211(
        this: *mut Self,
        args: V_String_,
        args_2: V_Word64,
        args_3: StringAtOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringAtOp_7605(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringAtOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringAtContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String__V_Word64_Kind(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_StringAtOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_StringAtOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_160_5211_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_161_6080(
        this: *mut Self,
        args: V_String_,
        args_2: V_String_,
        args_3: StringComparisonOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_f600(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringComparisonOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringComparisonContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String__V_String__Kind(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_StringComparisonOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_StringComparisonOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_161_6080_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_162_2a7d(
        this: *mut Self,
        args: V_Smi,
        args_2: V_String_,
        args_3: V_String_,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringConcatOp_eae4(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringConcatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringConcatOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringConcatContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Smi_V_String__V_String_(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_StringConcatOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_StringConcatOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_162_2a7d_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_163_52da(this: *mut Self, args: V_String_, args_2: V_Word64) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_4593(&raw mut (*this).storage_, args, args_2);
        let reps = StringFromCodePointAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringFromCodePointAtOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringFromCodePointAtContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String__V_Word64(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_StringFromCodePointAtOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_StringFromCodePointAtOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_163_52da_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_164_883b(
        this: *mut Self,
        args: V_String_,
        args_2: V_String_,
        args_3: V_Smi,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringIndexOfOp_829a(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringIndexOfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringIndexOfOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringIndexOfContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String__V_String__V_Smi(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_StringIndexOfOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_StringIndexOfOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_164_883b_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_165_5367(this: *mut Self, args: V_String_) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringLengthOp_V_String_(&raw mut (*this).storage_, args);
        let reps = StringLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringLengthOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringLengthContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String_(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_StringLengthOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_StringLengthOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_165_5367_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_180_751e(
        this: *mut Self,
        args: V_JSFunction,
        args_2: V_Object,
        args_3: V_Object,
        args_4: V_Union_String__Undefined,
        args_5: V_LazyFrameState,
        args_6: V_Context,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_b25b(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = StringLocaleCompareIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringLocaleCompareIntlOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringLocaleCompareIntlContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSFunction_b63a(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_6_StringLocaleCompareIntlOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_6_StringLocaleCompareIntlOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_180_751e_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_166_9e71(this: *mut Self, args: V_String_, args_2: V_String_) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_8726(&raw mut (*this).storage_, args, args_2);
        let reps = StringOrOddballStrictEqualOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringOrOddballStrictEqualOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringOrOddballStrictEqualContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String__V_String_(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_StringOrOddballStrictEqualOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_StringOrOddballStrictEqualOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_166_9e71_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_168_5f45(
        this: *mut Self,
        args: V_String_,
        args_2: V_Word32,
        args_3: V_Word32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_f5ee(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringSubstringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringSubstringOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringSubstringContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String__V_Word32_V_Word32(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_StringSubstringOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_StringSubstringOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_168_5f45_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_181_9795(
        this: *mut Self,
        args: V_String_,
        args_2: V_LazyFrameState,
        args_3: V_Context,
        args_4: StringToCaseIntlOp_Kind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_d92b(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = StringToCaseIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_StringToCaseIntlOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceStringToCaseIntlContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_String__ffc8(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_StringToCaseIntlOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_StringToCaseIntlOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_181_9795_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_6_450f(
        this: *mut Self,
        args: V_Word32,
        args_2: Vector_Case,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SwitchOp_cc92(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = SwitchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_SwitchOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceSwitchContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_901b(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_SwitchOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_SwitchOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_6_450f_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_79_9743(
        this: *mut Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_TaggedBitcastOp_e256(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TaggedBitcastOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TaggedBitcastOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTaggedBitcastContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_OpIndex_4abe(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_TaggedBitcastOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_TaggedBitcastOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_79_9743_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_2_b03a(
        this: *mut Self,
        args: V_CallTarget,
        args_2: Vector_const_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_TailCallOp_918d(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = TailCallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TailCallOp::inputs(operation as *mut OperationT_TailCallOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTailCallContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_CallTarget_282c(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        TailCallOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_2_b03a_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_171_fab7(
        this: *mut Self,
        args: V_JSArray,
        args_2: V_Word64,
        args_3: V_Any,
        args_4: TransitionAndStoreArrayElementOp_Kind,
        args_5: MaybeHandle_Map,
        args_6: MaybeHandle_Map,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_39dd(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = TransitionAndStoreArrayElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TransitionAndStoreArrayElementOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTransitionAndStoreArrayElementContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSArray_eb6e(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_62d3::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_62d3,
            ExplicitTruncationReducer_14fc_ReduceOperation_171_fab7_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_172_fa01(this: *mut Self, args: V_HeapObject, args_2: ElementsTransition) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_437e(&raw mut (*this).storage_, args, args_2);
        let reps = TransitionElementsKindOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TransitionElementsKindOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTransitionElementsKindContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_HeapObject_ElementsTransition(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_TransitionElementsKindOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_TransitionElementsKindOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_172_fa01_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_173_8995(
        this: *mut Self,
        args: V_HeapObject,
        args_2: V_Map,
        args_3: V_EagerFrameState,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_4a6f(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TransitionElementsKindOrCheckMapOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_f9dd::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTransitionElementsKindOrCheckMapContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_HeapObject_270f(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_e1e1::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_e1e1,
            ExplicitTruncationReducer_14fc_ReduceOperation_173_8995_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_94_e03d(
        this: *mut Self,
        args: V_Word32,
        args_2: OptionalV_EagerFrameState,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_TrapIfOp_0d06(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TrapIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TrapIfOp::inputs(operation as *mut OperationT_TrapIfOp);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTrapIfContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_3df0(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        TrapIfOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_94_e03d_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_140_939f(
        this: *mut Self,
        args: V_JSPrimitive,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ad7c(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = TruncateJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TruncateJSPrimitiveToUntaggedOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSPrimitive_8da0(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_3461::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_3461,
            ExplicitTruncationReducer_14fc_ReduceOperation_140_939f_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_141_927e(
        this: *mut Self,
        args: V_JSPrimitive,
        args_2: V_EagerFrameState,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_7281(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TruncateJSPrimitiveToWord32OrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_8435::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSPrimitive_e6d8(args, args_2, args_3, args_4)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_c8bc::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_c8bc,
            ExplicitTruncationReducer_14fc_ReduceOperation_141_927e_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_77_6b10(
        this: *mut Self,
        args: V_Float,
        args_2: TryChangeOp_Kind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_TryChangeOp_734a(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TryChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TryChangeOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTryChangeContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Float_Kind_96f1(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_TryChangeOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_TryChangeOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_77_6b10_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_167_2a04(this: *mut Self, args: V_JSTypedArray, args_2: ElementsKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_fe05(&raw mut (*this).storage_, args, args_2);
        let reps = TypedArrayLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_TypedArrayLengthOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceTypedArrayLengthContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSTypedArray_ElementsKind(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_TypedArrayLengthOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_1_TypedArrayLengthOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_167_2a04_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_3_ReduceUnreachableContinuation(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_UnreachableOp(&raw mut (*this).storage_);
        let reps = UnreachableOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_UnreachableOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceUnreachableContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_0_UnreachableOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_0_UnreachableOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_3_ReduceUnreachableContinuation_Lambda { this_: this },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_146_19cd(this: *mut Self, args: V_JSWeakCollection, args_2: V_Object) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_7d0d(&raw mut (*this).storage_, args, args_2);
        let reps = WeakCollectionGetOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_WeakCollectionGetOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceWeakCollectionGetContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_JSWeakCollection_V_Object(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_WeakCollectionGetOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_2_WeakCollectionGetOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_146_19cd_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_66_b6a5(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: V_Word32,
        args_4: V_Word32,
        args_5: Word32PairBinopOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_4901(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = Word32PairBinopOp::inputs_rep(operation, &raw const (*this).inputs_rep_storage_);
        let inputs = OperationT_Word32PairBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceWord32PairBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_74d7(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_4_Word32PairBinopOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_4_Word32PairBinopOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_66_b6a5_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_64_5bb9(
        this: *mut Self,
        args: V_Word32,
        args_2: V_Word32,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_WordBinopOp_616f(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = WordBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_WordBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceWordBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_1e50(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_WordBinopOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f99db(operation as *const FixedArityOperationT_2_WordBinopOp, ExplicitTruncationReducer_14fc_ReduceOperation_64_5bb9_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_64_62b4(
        this: *mut Self,
        args: V_Word64,
        args_2: V_Word64,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_WordBinopOp_50dd(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = WordBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_WordBinopOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceWordBinopContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_3ea0(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_2_WordBinopOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_1d62b(operation as *const FixedArityOperationT_2_WordBinopOp, ExplicitTruncationReducer_14fc_ReduceOperation_64_62b4_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_123_d578(
        this: *mut Self,
        args: V_Word,
        args_2: V_Word,
        args_3: V_EagerFrameState,
        args_4: WordBinopDeoptOnOverflowOp_Kind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_6a55(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = WordBinopDeoptOnOverflowOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_WordBinopDeoptOnOverflowOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceWordBinopDeoptOnOverflowContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word_V_Word_31d5(args, args_2, args_3, args_4, args_5, args_6, args_7)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_3_WordBinopDeoptOnOverflowOp::Explode_Lambda_IdentityMapper(
            operation as *const FixedArityOperationT_3_WordBinopDeoptOnOverflowOp,
            ExplicitTruncationReducer_14fc_ReduceOperation_123_d578_Lambda { this_: this },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_71_4359(
        this: *mut Self,
        args: V_Word32,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_WordUnaryOp_3e56(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = WordUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_WordUnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceWordUnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word32_Kind_WordRepresentation(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_WordUnaryOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_d11fe(operation as *const FixedArityOperationT_1_WordUnaryOp, ExplicitTruncationReducer_14fc_ReduceOperation_71_4359_Lambda { this_: this }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_71_0bc5(
        this: *mut Self,
        args: V_Word64,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_WordUnaryOp_abc0(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = WordUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT_WordUnaryOp::inputs(&raw mut (*operation).base.base);
        let mut has_truncation: bool = false;
        for i in 0..reps.size() {
            if op_eq_MaybeRegisterRepresentation(*reps.op_index(i), MaybeRegisterRepresentation::Word32()) {
                let actual_inputs_rep = Operation::outputs_rep(Graph::Get_const(
                    Assembler_ee4f::input_graph(Self::Asm(this)),
                    *inputs.op_index(i),
                ));
                // We ignore any input operation that produces more than one value.
                // These cannot be consumed directly and therefore require a projection.
                // Assumption: A projection never performs an implicit truncation from
                // word64 to word32.
                if actual_inputs_rep.size() == 1
                    && op_eq_MaybeRegisterRepresentation(
                        (*actual_inputs_rep.op_index(0)).base,
                        RegisterRepresentation::Word64().base,
                    )
                {
                    has_truncation = true;
                    *inputs.op_index(i) = UniformReducerAdapter_2e55::ReduceChange_OpIndex_Kind_8269(
                        this as *mut UniformReducerAdapter_2e55,
                        *inputs.op_index(i),
                        change_op_kind::kTruncate,
                        change_op_assumption::kNoAssumption,
                        RegisterRepresentation::Word64(),
                        RegisterRepresentation::Word32(),
                    );
                }
            }
        }
        if !has_truncation {
            // Just call the regular Reduce without any remapped values.
            return UniformReducerAdapter_9d63_ReduceWordUnaryContinuation::new(
                this as *mut SimplifiedOptimizationReducer_52fc,
            )
            .Reduce_V_Word64_Kind_WordRepresentation(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT_1_WordUnaryOp::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b76fd(operation as *const FixedArityOperationT_1_WordUnaryOp, ExplicitTruncationReducer_14fc_ReduceOperation_71_0bc5_Lambda { this_: this }, &raw mut mapper)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_72_7c24_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_148_8f49_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_127_c6df_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_73_afeb_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_102_31cc_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_7_1be4_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_121_52b5_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_123_d578_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_80_e8ec_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_75_20e4_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_18_9dd6_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_71_0bc5_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_3d74_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_187_850f_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_db1b_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_80_a4e2_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_70_bf11_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_130_d390_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_81_1f86_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_2f82_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_106_8ae0_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_43_7e03_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_75_1735_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_1_6639_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_147_cfbe_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_74_305a_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_92_c2bb_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_105_da76_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_129_0284_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_82_efd1_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_157_3e54_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_2_b03a_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_94_e03d_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_101_f446_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_138_a909_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_3_ReduceUnreachableContinuation_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_86_85ce_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_139_19de_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_162_2a7d_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_137_8041_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_117_7247_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_158_27de_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_150_1f64_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_100_fd17_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_163_52da_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_89_8e27_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_186_71e6_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_78_09fb_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_134_e5b6_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_75_6e30_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_153_51a8_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_80_2c29_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_87_d073_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_168_5f45_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_65_db70_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_114_3316_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_70_7827_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_38_3905_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_181_9795_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_82_c18d_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_103_dac3_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_82_f699_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_6994_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_124_a671_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_95_b155_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_165_5367_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_80_3c6e_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_41_ddf5_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_39_cd5e_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_172_fa01_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_154_0094_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_107_ReduceDebugBreakContinuation_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_173_8995_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_183_22ac_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_142_4bce_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_75_62e4_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_145_2806_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_156_48f0_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_82_1a8d_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_185_bd9b_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_159_6e24_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_b4b2_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_166_9e71_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_146_19cd_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_90_82c1_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_140_939f_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_128_330d_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_180_751e_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_143_7fed_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_152_f0a7_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_135_d366_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_132_066b_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_77_6b10_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_96_5081_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_167_2a04_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_175_7f0c_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_120_053d_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_126_d9ee_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_136_1771_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_3e2a_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_79_9743_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_45_4112_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_93_a8c3_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_74_479a_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_177_363a_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_83_ff42_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_74_cdea_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_119_79a1_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_149_d44c_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_112_2813_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_171_fab7_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_85_3697_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_75_7c8c_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_118_d63e_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_161_6080_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_144_1a38_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_4_8dd2_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_74f6_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_88_68dd_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_82_c6d0_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_151_436e_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_110_a677_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_111_143f_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_170_5236_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_80_c3d5_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_5_e5cc_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_72_0cc8_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_64_62b4_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_84_6cc6_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_66_b6a5_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_184_fdf3_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_44_1d43_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_6_450f_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_116_0c5c_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_82_6dfc_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_160_5211_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_133_51e1_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_91_73ad_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_46_b532_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_65_22c5_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_164_883b_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_155_3738_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_125_62ae_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_109_07db_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_122_bf39_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_131_4d06_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_141_927e_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_71_4359_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_42_93ac_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_76_da5f_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_82_e37d_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_73_f532_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_64_5bb9_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_3_ReduceUnreachableContinuation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceUnreachableContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_103_dac3_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCatchBlockBeginContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce()
        .base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_95_b155_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadStackPointerContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_107_ReduceDebugBreakContinuation_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceDebugBreakContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_185_bd9b_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceMajorGCForCompilerTestingContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_83_ff42_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadRootRegisterContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_116_0c5c_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceGetContinuationPreservedEmbedderDataContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_112_2813_Lambda {
    #[inline]
    pub unsafe fn call_const_i8_ptr(this: *const Self, args: *const i8) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCommentContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_const_i8_ptr(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_89_8e27_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, args: i32) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceOsrValueContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_i32(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_91_73ad_Lambda {
    #[inline]
    pub unsafe fn call_i32_i32_bool(this: *const Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStackSlotContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_i32_i32_bool(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_88_68dd_Lambda {
    #[inline]
    pub unsafe fn call_i32_6bbf(
        this: *const Self,
        args: i32,
        args_2: RegisterRepresentation,
        args_3: *const i8,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceParameterContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_i32_034e(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_101_f446_Lambda {
    #[inline]
    pub unsafe fn call_Vector_OpIndex_31d4(
        this: *const Self,
        args: Vector_OpIndex,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFrameStateContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Vector_OpIndex_d787(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_100_fd17_Lambda {
    #[inline]
    pub unsafe fn call_Vector_OpIndex_d96a(
        this: *const Self,
        args: Vector_OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReducePhiContinuation::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_Vector_OpIndex_3c4c(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_105_da76_Lambda {
    #[inline]
    pub unsafe fn call_Vector_OpIndex(this: *const Self, args: Vector_OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceMakeTupleContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Vector_OpIndex(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_158_27de_Lambda {
    #[inline]
    pub unsafe fn call_AbortReason(this: *const Self, args: AbortReason) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceRuntimeAbortContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_AbortReason(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_111_143f_Lambda {
    #[inline]
    pub unsafe fn call_AtomicMemoryOrder(this: *const Self, args: AtomicMemoryOrder) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceMemoryBarrierContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_AtomicMemoryOrder(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_118_d63e_Lambda {
    #[inline]
    pub unsafe fn call_Kind_i32(this: *const Self, args: ArgumentsLengthOp_Kind, args_2: i32) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceArgumentsLengthContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_i32(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_1_6639_Lambda {
    #[inline]
    pub unsafe fn call_Block_ptr_bool(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceGotoContinuation::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_Block_ptr_bool(args, args_2)
            .base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_82_6dfc_Lambda {
    #[inline]
    pub unsafe fn call_Kind_Storage(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_Storage(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_82_efd1_Lambda {
    #[inline]
    pub unsafe fn call_Kind_Storage(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_Storage(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_82_e37d_Lambda {
    #[inline]
    pub unsafe fn call_Kind_Storage(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_Storage(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_82_c6d0_Lambda {
    #[inline]
    pub unsafe fn call_Kind_Storage(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_Storage(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_82_1a8d_Lambda {
    #[inline]
    pub unsafe fn call_Kind_Storage(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_Storage(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_82_f699_Lambda {
    #[inline]
    pub unsafe fn call_Kind_Storage(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_Storage(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_82_c18d_Lambda {
    #[inline]
    pub unsafe fn call_Kind_Storage(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind_Storage(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_92_c2bb_Lambda {
    #[inline]
    pub unsafe fn call_Kind(this: *const Self, args: FrameConstantOp_Kind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFrameConstantContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Kind(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_75_6e30_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_b715(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_ba1b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_84_6cc6_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_359f(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: LoadOp_Kind,
        args_4: MemoryRepresentation,
        args_5: RegisterRepresentation,
        args_6: i32,
        args_7: u8,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadContinuation::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_OpIndex_1168(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_86_85ce_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_1c2a(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OpIndex,
        args_4: LoadOp_Kind,
        args_5: MemoryRepresentation,
        args_6: WriteBarrierKind,
        args_7: optional_AtomicMemoryOrder,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStoreContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_ddf6(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_81_1f86_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_RegisterRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReducePendingLoopPhiContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_RegisterRepresentation(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_79_9743_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_17c2(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: RegisterRepresentation,
        args_4: TaggedBitcastOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTaggedBitcastContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_4abe(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_175_7f0c_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_1025(
        this: *const Self,
        args: OpIndex,
        args_2: RegisterRepresentation,
        args_3: Type,
        args_4: bool,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCheckTurboshaftTypeOfContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_14b7(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_151_436e_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_f639(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadTypedElementContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_5e46(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_154_0094_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_e932(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStoreTypedElementContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_9745(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_121_52b5_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind(this: *const Self, args: OpIndex, args_2: BigIntUnaryOp_Kind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceBigIntUnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_120_053d_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceBigIntComparisonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_119_79a1_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceBigIntBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_OpIndex_Kind(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_186_71e6_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OptionalOpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: JSStackCheckOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceJSStackCheckContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OptionalOpIndex_Kind(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_18_9dd6_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ModuleTypeIndex(this: *const Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceRttCanonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_ModuleTypeIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_172_fa01_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ElementsTransition(
        this: *const Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTransitionElementsKindContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_ElementsTransition(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_127_c6df_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_1f8b(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet_MapRef,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCompareMapsContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_899a(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_173_8995_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_4c18(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTransitionElementsKindOrCheckMapContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_7c2c(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_125_62ae_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_63df(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: NameRef,
        args_4: WeakHomomorphicFixedArrayRef,
        args_5: i32,
        args_6: bool,
        args_7: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCheckHomomorphicContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_f63d(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_126_d9ee_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_4647(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet_MapRef,
        args_5: CheckMapsFlags,
        args_6: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCheckMapsContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_02e6(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_85_3697_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_f92a(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: LoadOp_Kind,
        args_4: TrustedPointerTagRange,
        args_5: i32,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadTrustedPointerContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_eb3a(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_142_4bce_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind(this: *const Self, args: OpIndex, args_2: DoubleArrayMinMaxOp_Kind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceDoubleArrayMinMaxContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_171_fab7_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_594b(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: TransitionAndStoreArrayElementOp_Kind,
        args_5: MaybeHandle_Map,
        args_6: MaybeHandle_Map,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTransitionAndStoreArrayElementContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_f2ca(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_180_751e_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_6c1d(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: OpIndex,
        args_7: LazyDeoptOnThrow,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringLocaleCompareIntlContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_4d33(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_183_22ac_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_f687(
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
        UniformReducerAdapter_9d63_ReduceLoadDictionaryFieldContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_4286(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_167_2a04_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ElementsKind(this: *const Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTypedArrayLengthContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_ElementsKind(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_146_19cd_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceWeakCollectionGetContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_117_7247_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSetContinuationPreservedEmbedderDataContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_87_d073_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceRetainContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_134_e5b6_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConvertContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_Kind(args, args_2, args_3)
        .base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_130_d390_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_c31e(
        this: *const Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceObjectIsNumericValueContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_dc0c(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_129_0284_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_InputAssumptions(
        this: *const Self,
        args: OpIndex,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceObjectIsContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_InputAssumptions(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_145_2806_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFindOrderedHashEntryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_143_7fed_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceEnsureWritableFastElementsContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_132_066b_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Mode(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: SameValueOp_Mode,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSameValueContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Mode(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_124_a671_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_OpIndex(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCheckEqualsInternalizedStringContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_155_3738_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_25a9(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceMaybeGrowFastElementsContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_884e(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_122_bf39_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_d362(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle_FeedbackCell,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCheckedClosureContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_859e(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_137_8041_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_f390(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_19f1(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_148_8f49_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadFieldByIndexContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_150_1f64_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadStackArgumentContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_152_f0a7_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_6bce(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStoreDataViewElementContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_145a(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_147_cfbe_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_07ae(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadDataViewElementContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_02ea(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_156_48f0_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_CreateArgumentsType_i32(
        this: *const Self,
        args: OpIndex,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceNewArgumentsElementsContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_CreateArgumentsType_i32(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_162_2a7d_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_OpIndex(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringConcatContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_114_3316_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceAbortCSADcheckContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_165_5367_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringLengthContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_166_9e71_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringOrOddballStrictEqualContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_161_6080_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringComparisonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_164_883b_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_OpIndex(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringIndexOfContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_181_9795_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_37c6(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: StringToCaseIntlOp_Kind,
        args_5: LazyDeoptOnThrow,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringToCaseIntlContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_020e(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_168_5f45_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_OpIndex(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringSubstringContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_163_52da_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringFromCodePointAtContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_160_5211_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStringAtContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_136_1771_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_655a(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToUntaggedContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_9a0b(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_140_939f_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_def0(
        this: *const Self,
        args: OpIndex,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTruncateJSPrimitiveToUntaggedContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_e2c4(args, args_2, args_3)
        .base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_135_d366_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_d2ee(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConvertJSPrimitiveToObjectContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_ebb9(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_141_927e_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_0e9d(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_c502(args, args_2, args_3, args_4)
        .base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_106_8ae0_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_u16_a306(
        this: *const Self,
        args: OpIndex,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceProjectionContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_u16_20a4(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_43_7e03_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind(this: *const Self, args: OpIndex, args_2: Simd128SplatOp_Kind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128SplatContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_109_07db_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_3e28(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OptionalOpIndex,
        args_5: AtomicRMWOp_BinOp,
        args_6: RegisterRepresentation,
        args_7: MemoryRepresentation,
        args_8: MemoryAccessKind,
        args_9: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceAtomicRMWContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_aec8(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_7_1be4_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_56fc(this: *const Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceDeoptimizeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_0c8d(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_177_363a_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_FeedbackSource(this: *const Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        UniformReducerAdapter_9d63_ReducePrepareForLoopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_FeedbackSource(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_3d74_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_4b1e(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_db1b_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_7b29(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_73_afeb_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_FloatRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFloatUnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_FloatRepresentation(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_75_7c8c_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_c7df(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_ba1b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_65_db70_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_9186(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFloatBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_6e7b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_b4b2_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_30cd(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_3e2a_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_5972(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_73_f532_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_FloatRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFloatUnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_FloatRepresentation(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_131_4d06_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFloat64SameValueContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_75_20e4_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_d83a(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_ba1b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_65_22c5_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_3055(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFloatBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_6e7b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_144_1a38_Lambda {
    #[inline]
    pub unsafe fn call_V_LazyFrameState_efc8(
        this: *const Self,
        args: V_LazyFrameState,
        args_2: OpIndex,
        args_3: V_Context,
        args_4: Vector_OpIndex,
        args_5: *const FastApiCallParameters,
        args_6: Vector_const_RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFastApiCallContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_V_LazyFrameState_3a47(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_128_330d_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_dd22(
        this: *const Self,
        args: OpIndex,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceFloatIsContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_fad8(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_77_6b10_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_ba6d(
        this: *const Self,
        args: OpIndex,
        args_2: TryChangeOp_Kind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTryChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_9ab1(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_138_a909_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_87f8(
        this: *const Self,
        args: OpIndex,
        args_2: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        args_3: RegisterRepresentation,
        args_4: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        args_5: CheckForMinusZeroMode,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConvertUntaggedToJSPrimitiveContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_cc5b(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_133_51e1_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_ab2c(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ChangeOrDeoptOp_Kind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeOrDeoptContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_4e13(args, args_2, args_3, args_4, args_5)
        .base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_139_19de_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_ef02(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceConvertWordToSmiOrDeoptContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_9e88(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_123_d578_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_7ff0(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: WordBinopDeoptOnOverflowOp_Kind,
        args_5: WordRepresentation,
        args_6: FeedbackSource,
        args_7: CheckForMinusZeroMode,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceWordBinopDeoptOnOverflowContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_7eb2(args, args_2, args_3, args_4, args_5, args_6, args_7)
        .base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_74_305a_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_a1e7(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceShiftContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_f31a(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_2_b03a_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_a7e6(
        this: *const Self,
        args: OpIndex,
        args_2: Vector_OpIndex,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTailCallContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_151d(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_102_31cc_Lambda {
    #[inline]
    pub unsafe fn call_V_CallTarget_f64b(
        this: *const Self,
        args: V_CallTarget,
        args_2: OptionalV_LazyFrameState,
        args_3: Vector_OpIndex,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceCallContinuation::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_CallTarget_c28e(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_45_4112_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_u8(
        this: *const Self,
        args: OpIndex,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128ExtractLaneContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_u8(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_42_93ac_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind(this: *const Self, args: OpIndex, args_2: Simd128TestOp_Kind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128TestContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_39_cd5e_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind(this: *const Self, args: OpIndex, args_2: Simd128UnaryOp_Kind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128UnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_46_b532_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Kind_u8(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128ReplaceLaneContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Kind_u8(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_38_3905_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128BinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_44_1d43_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128TernaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_OpIndex_Kind(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_41_ddf5_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_Kind(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSimd128ShiftContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_Kind(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_159_6e24_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_const_i8_ptr(this: *const Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStaticAssertContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_const_i8_ptr(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_4_8dd2_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Vector_OpIndex(this: *const Self, args: OpIndex, args_2: Vector_OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceReturnContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Vector_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_6_450f_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_3ae8(
        this: *const Self,
        args: OpIndex,
        args_2: Vector_Case,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSwitchContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_4aa0(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_187_850f_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ExternalPointerTagRange(
        this: *const Self,
        args: OpIndex,
        args_2: ExternalPointerTagRange,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadExternalPointerContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_ExternalPointerTagRange(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_5_e5cc_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_c55e(
        this: *const Self,
        args: OpIndex,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceBranchContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_f59e(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_2f82_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_1670(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_da5f_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_c61b(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_94_e03d_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_397c(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceTrapIfContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_218e(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_72_7c24_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_WordRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceOverflowCheckedUnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_WordRepresentation(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_170_5236_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_OpIndex(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceNewConsStringContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_OpIndex(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_80_c3d5_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_f1fd(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_a8b3(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_80_a4e2_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_871e(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_a8b3(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_93_a8c3_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_90f1(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceDeoptimizeIfContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_f3c6(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_80_e8ec_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_03bd(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_a8b3(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_78_09fb_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceBitcastWord32PairToFloat64Continuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_75_1735_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_0375(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_ba1b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_70_7827_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_6c84(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceOverflowCheckedBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_9553(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_74_479a_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_cb73(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceShiftContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_f31a(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_80_2c29_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_96f5(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_a8b3(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_66_b6a5_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_09b9(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: OpIndex,
        args_5: Word32PairBinopOp_Kind,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceWord32PairBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_76c1(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_64_5bb9_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_60d2(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceWordBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_db00(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_80_3c6e_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_dbab(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSelectContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_a8b3(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_71_4359_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_WordRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceWordUnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_WordRepresentation(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_96_5081_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceSetStackPointerContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_149_d44c_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex(this: *const Self, args: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceLoadMessageContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_184_fdf3_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_9d39(
        this: *const Self,
        args: OpIndex,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceAllocateContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_453e(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_90_82c1_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_StackCheckKind(this: *const Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStackPointerGreaterThanContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_StackCheckKind(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_6994_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_016f(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_76_74f6_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_dc3e(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceChangeContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_157_3e54_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_AllocationType(
        this: *const Self,
        args: OpIndex,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceNewArrayContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_AllocationType(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_110_a677_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_0cdc(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: OptionalOpIndex,
        args_4: OptionalOpIndex,
        args_5: OptionalOpIndex,
        args_6: OptionalOpIndex,
        args_7: AtomicWord32PairOp_Kind,
        args_8: i32,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceAtomicWord32PairContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_13d6(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_72_0cc8_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_WordRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceOverflowCheckedUnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_WordRepresentation(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_153_51a8_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(this: *const Self, args: OpIndex, args_2: OpIndex) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceStoreMessageContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_74_cdea_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_cd51(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceShiftContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_f31a(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_75_62e4_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_4c5a(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceComparisonContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_ba1b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_70_bf11_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_a4f2(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceOverflowCheckedBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_9553(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_64_62b4_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_1e50(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceWordBinopContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_db00(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_71_0bc5_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Kind_WordRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        UniformReducerAdapter_9d63_ReduceWordUnaryContinuation::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_WordRepresentation(args, args_2, args_3)
    }
}
