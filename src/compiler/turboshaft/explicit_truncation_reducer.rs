// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/explicit-truncation-reducer.h

use crate::include::v8_internal::{ExternalPointerTag, TagRange};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::LazyDeoptOnThrowTag;
use crate::src::base::flags::Flags;
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_ac348};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::codegen::external_reference::ExternalReference;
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
use crate::src::compiler::turboshaft::assembler::{AssemblerData, Assembler_ee4f};
use crate::src::compiler::turboshaft::deopt_data::FrameStateData;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, CallTarget, EagerFrameState, Float, FloatWithBits, LazyFrameState, OpIndex, OptionalOpIndex, OptionalV, V,
    V_Union_String__Undefined, V_Untagged, Word, WordWithBits,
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
    ConvertWordToSmiOrDeoptOp_InputInterpretation, CreateOperation_13bd, CreateOperation_17d9, CreateOperation_1ee2,
    CreateOperation_205f, CreateOperation_39dd, CreateOperation_3a4f, CreateOperation_3f87, CreateOperation_437e,
    CreateOperation_4593, CreateOperation_4901, CreateOperation_4a6f, CreateOperation_57bb, CreateOperation_5b57,
    CreateOperation_60ad, CreateOperation_6102, CreateOperation_622b, CreateOperation_65b1, CreateOperation_6a55,
    CreateOperation_6d09, CreateOperation_7281, CreateOperation_7d0d, CreateOperation_8661, CreateOperation_8726,
    CreateOperation_9623, CreateOperation_AbortCSADcheckOp_V_String_, CreateOperation_AllocateOp_1183,
    CreateOperation_ArgumentsLengthOp_Kind_i32, CreateOperation_AtomicRMWOp_f41a, CreateOperation_BigIntBinopOp_b646,
    CreateOperation_BigIntUnaryOp_V_BigInt_Kind, CreateOperation_BranchOp_c239, CreateOperation_CallOp_0adb,
    CreateOperation_CatchBlockBeginOp, CreateOperation_ChangeOrDeoptOp_8a11, CreateOperation_CheckMapsOp_ccb6,
    CreateOperation_CheckedClosureOp_faee, CreateOperation_CommentOp_const_i8_ptr, CreateOperation_CompareMapsOp_acaa,
    CreateOperation_ComparisonOp_a2aa, CreateOperation_ConstantOp_Kind_7b60, CreateOperation_ConstantOp_Kind_Float32,
    CreateOperation_ConstantOp_Kind_Float64, CreateOperation_ConstantOp_Kind_Storage,
    CreateOperation_ConstantOp_Kind_Tagged_Smi, CreateOperation_ConstantOp_Kind_c8bb,
    CreateOperation_ConstantOp_Kind_usize, CreateOperation_ConvertOp_V_Object_Kind_Kind, CreateOperation_DebugBreakOp,
    CreateOperation_DeoptimizeIfOp_976d, CreateOperation_DeoptimizeOp_e73a, CreateOperation_FastApiCallOp_233e,
    CreateOperation_FloatIsOp_6e65, CreateOperation_FloatRepresentation, CreateOperation_FrameConstantOp_Kind,
    CreateOperation_FrameStateOp_de82, CreateOperation_GotoOp_Block_ptr_bool, CreateOperation_JSStackCheckOp_adf9,
    CreateOperation_LoadMessageOp_V_Word64, CreateOperation_LoadOp_OpIndex_ef9d, CreateOperation_LoadRootRegisterOp,
    CreateOperation_LoadStackPointerOp, CreateOperation_MajorGCForCompilerTestingOp,
    CreateOperation_MakeTupleOp_Vector_const_V_Any, CreateOperation_MemoryBarrierOp_372a,
    CreateOperation_NewArrayOp_d312, CreateOperation_NewConsStringOp_1f10, CreateOperation_ObjectIsOp_c965,
    CreateOperation_OsrValueOp_i32, CreateOperation_ParameterOp_i32_d238, CreateOperation_PendingLoopPhiOp_c24f,
    CreateOperation_PhiOp_0e1b, CreateOperation_PrepareForLoopOp_49dc, CreateOperation_ProjectionOp_038f,
    CreateOperation_RetainOp_V_Object, CreateOperation_ReturnOp_08ff, CreateOperation_RttCanonOp_e8bd,
    CreateOperation_RuntimeAbortOp_AbortReason, CreateOperation_SameValueOp_c1b4, CreateOperation_SelectOp_3491,
    CreateOperation_SetStackPointerOp_V_Word64, CreateOperation_ShiftOp_V_Word_d2fd,
    CreateOperation_Simd128BinopOp_fdc3, CreateOperation_Simd128ShiftOp_49fd,
    CreateOperation_Simd128SplatOp_V_Any_Kind, CreateOperation_Simd128TernaryOp_14a6,
    CreateOperation_Simd128TestOp_V_Simd128_Kind, CreateOperation_Simd128UnaryOp_V_Simd128_Kind,
    CreateOperation_SmallVector_usize_32_ref_T_V_Word32_Kind_WordRe,
    CreateOperation_SmallVector_usize_32_ref_V_Word32_T_T_RegisterR, CreateOperation_StackSlotOp_i32_i32_bool,
    CreateOperation_StaticAssertOp_dcd2, CreateOperation_StoreMessageOp_V_Word64_V_Object,
    CreateOperation_StoreOp_OpIndex_a619, CreateOperation_StringAtOp_7605, CreateOperation_StringConcatOp_eae4,
    CreateOperation_StringIndexOfOp_829a, CreateOperation_StringLengthOp_V_String_, CreateOperation_SwitchOp_cc92,
    CreateOperation_TaggedBitcastOp_e256, CreateOperation_TailCallOp_918d, CreateOperation_TrapIfOp_0d06,
    CreateOperation_TryChangeOp_734a, CreateOperation_UnreachableOp, CreateOperation_a2bc, CreateOperation_a736,
    CreateOperation_ad7c, CreateOperation_af33, CreateOperation_b11a, CreateOperation_b25b, CreateOperation_b381,
    CreateOperation_b538, CreateOperation_bd7f, CreateOperation_be1f, CreateOperation_cd7a, CreateOperation_d2bb,
    CreateOperation_d92b, CreateOperation_e086, CreateOperation_e537, CreateOperation_e653, CreateOperation_e9e2,
    CreateOperation_ef3f, CreateOperation_f2cf, CreateOperation_f5ee, CreateOperation_f600, CreateOperation_fe05,
    CreateOperation_febc, DebugBreakOp, DeoptimizeIfOp, DeoptimizeOp, DoubleArrayMinMaxOp, DoubleArrayMinMaxOp_Kind,
    EnsureWritableFastElementsOp, FastApiCallOp, FastApiCallParameters, FindOrderedHashEntryOp,
    FindOrderedHashEntryOp_Kind, FixedArityOperationT, Float64SameValueOp, FloatBinopOp, FloatBinopOp_Kind, FloatIsOp,
    FloatUnaryOp, FloatUnaryOp_Kind, FrameConstantOp, FrameConstantOp_Kind, FrameStateOp,
    GetContinuationPreservedEmbedderDataOp, GotoOp, JSStackCheckOp, JSStackCheckOp_Kind, LoadDataViewElementOp,
    LoadDictionaryFieldOp, LoadExternalPointerOp, LoadFieldByIndexOp, LoadMessageOp, LoadOp, LoadOp_Kind,
    LoadRootRegisterOp, LoadStackArgumentOp, LoadStackPointerOp, LoadTrustedPointerOp, LoadTypedElementOp,
    MajorGCForCompilerTestingOp, MakeTupleOp, MaybeGrowFastElementsOp, MemoryBarrierOp, NewArgumentsElementsOp,
    NewArrayOp, NewArrayOp_Kind, NewConsStringOp, NumericKind, ObjectIsNumericValueOp, ObjectIsOp,
    ObjectIsOp_InputAssumptions, ObjectIsOp_Kind, OpEffects, Operation, OperationT, Operation_IdentityMapper,
    OsrValueOp, OverflowCheckedBinopOp, OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp,
    OverflowCheckedUnaryOp_Kind, ParameterOp, PendingLoopPhiOp, PhiOp, PrepareForLoopOp, ProjectionOp, RetainOp,
    ReturnOp, RttCanonOp, RuntimeAbortOp, SameValueOp, SameValueOp_Mode, SelectOp, SelectOp_Implementation,
    SetContinuationPreservedEmbedderDataOp, SetStackPointerOp, ShiftOp, ShiftOp_Kind, Simd128BinopOp,
    Simd128BinopOp_Kind, Simd128ExtractLaneOp, Simd128ExtractLaneOp_Kind, Simd128ReplaceLaneOp,
    Simd128ReplaceLaneOp_Kind, Simd128ShiftOp, Simd128ShiftOp_Kind, Simd128SplatOp, Simd128SplatOp_Kind,
    Simd128TernaryOp, Simd128TernaryOp_Kind, Simd128TestOp, Simd128TestOp_Kind, Simd128UnaryOp, Simd128UnaryOp_Kind,
    StackPointerGreaterThanOp, StackSlotOp, StaticAssertOp, StoreDataViewElementOp, StoreMessageOp, StoreOp,
    StoreTypedElementOp, StringAtOp, StringAtOp_Kind, StringComparisonOp, StringComparisonOp_Kind, StringConcatOp,
    StringFromCodePointAtOp, StringIndexOfOp, StringLengthOp, StringLocaleCompareIntlOp, StringOrOddballStrictEqualOp,
    StringSubstringOp, StringToCaseIntlOp, StringToCaseIntlOp_Kind, SwitchOp, SwitchOp_Case, TSCallDescriptor,
    TaggedBitcastOp, TaggedBitcastOp_Kind, TailCallOp, TransitionAndStoreArrayElementOp,
    TransitionAndStoreArrayElementOp_Kind, TransitionElementsKindOp, TransitionElementsKindOrCheckMapOp, TrapIfOp,
    TruncateJSPrimitiveToUntaggedOp, TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    TruncateJSPrimitiveToUntaggedOp_UntaggedKind, TruncateJSPrimitiveToWord32OrDeoptOp, TryChangeOp, TryChangeOp_Kind,
    TypedArrayLengthOp, UnreachableOp, WeakCollectionGetOp, Word32PairBinopOp, Word32PairBinopOp_Kind,
    WordBinopDeoptOnOverflowOp, WordBinopDeoptOnOverflowOp_Kind, WordBinopOp, WordBinopOp_Kind, WordUnaryOp,
    WordUnaryOp_Kind, change_op_assumption, change_op_kind,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Floa_a6545,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Floa_ba9ad,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Word_1c6bb,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Word_87bb9,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_WordRepresentat_c5409,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_WordRepresentat_dde3f,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_FloatRepresen_06481,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_FloatRepresen_55d37,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_WordRepresent_07a87,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_WordRepresent_755a7,
    turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_WordRepresent_77955,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MaybeRegisterRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
    op_eq_MaybeRegisterRepresentation,
};
use crate::src::compiler::turboshaft::simplified_optimization_reducer::SimplifiedOptimizationReducer_52fc;
use crate::src::compiler::turboshaft::types::Type;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapter, turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf,
    turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b,
    turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95,
    turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db,
    turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1,
    turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5,
    turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f,
    turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29,
    turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed,
    turboshaft_UniformReducerAdapter_ReduceBranchContinuation_e02ab,
    turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3,
    turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033,
    turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35,
    turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27,
    turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f,
    turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3,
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
    turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491,
    turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79,
    turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479,
    turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f,
    turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79,
    turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517,
    turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd,
    turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41,
    turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b,
    turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5,
    turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab,
    turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5,
    turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f,
    turboshaft_UniformReducerAdapter_ReduceGotoContinuation_8c871,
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
    turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3,
    turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b,
    turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01,
    turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7,
    turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d,
    turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d,
    turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db,
    turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809,
    turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251,
    turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059,
    turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301,
    turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27,
    turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573,
    turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61,
    turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7,
    turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185,
    turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5,
    turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79,
    turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b,
    turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3,
    turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627,
    turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b,
    turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7,
    turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb,
    turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5,
    turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb,
    turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d,
    turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313,
    turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23,
    turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63,
    turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419,
    turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7,
    turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9,
    turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3,
    turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907,
    turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735,
    turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d,
    turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39,
    turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f,
    turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261,
    turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5,
    turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9,
    turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631,
    turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347,
    turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99,
    turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d,
    turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33,
    turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561,
    turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d,
    turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65,
    turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb,
    turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223,
    turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647,
    turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b,
    turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61,
    turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79,
    turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f,
    turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b,
    turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761,
    turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05,
    turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer_ed69;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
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
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::union::JSPrimitive;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::wasm::value_type::ModuleTypeIndex;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_containers::ZoneVector;

/// This reducer adds explicit int64 -> int32 truncation operations. This is
/// needed as Turbofan does not have an explicit truncation operation.
/// TODO(12783): Once the Turboshaft graph is not created from Turbofan, this
/// reducer can be removed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc {
    pub base: UniformReducerAdapter<SimplifiedOptimizationReducer_52fc>,
    pub inputs_rep_storage_: ZoneVector<MaybeRegisterRepresentation>,
    pub storage_: base_SmallVector_fb147<usize, 32>,
}

impl ExplicitTruncationReducer_14fc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UniformReducerAdapter::<SimplifiedOptimizationReducer_52fc>::turboshaft_ctor_96fbd(
            this as *mut UniformReducerAdapter<SimplifiedOptimizationReducer_52fc>,
        );
        (*this).inputs_rep_storage_ =
            ZoneVector::<MaybeRegisterRepresentation>::new(Assembler_ee4f::phase_zone(Self::Asm(this)));
        <base_SmallVector_fb147<usize, 32>>::ctor::<{ base_kInlineSize_ac348 }>(&raw mut (*this).storage_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <base_SmallVector_fb147<usize, 32>>::base_dtor_3888b(&raw mut (*this).storage_);
        UniformReducerAdapter::<SimplifiedOptimizationReducer_52fc>::turboshaft_dtor_175c6(
            this as *mut UniformReducerAdapter<SimplifiedOptimizationReducer_52fc>,
        );
    }

    #[inline]
    pub unsafe fn Asm(this: *mut Self) -> *mut Assembler_ee4f {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut Assembler_ee4f
    }

    #[inline]
    pub unsafe fn ReduceOperation_114_3316(this: *mut Self, args: V<String_>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_AbortCSADcheckOp_V_String_(&raw mut (*this).storage_, args);
        let reps = AbortCSADcheckOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<AbortCSADcheckOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_String__const_147_782d0(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, AbortCSADcheckOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_e5570(operation as *const FixedArityOperationT<1, AbortCSADcheckOp>, ExplicitTruncationReducer_14fc_ReduceOperation_114_3316_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_184_fdf3(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: AllocationType,
        args_3: AllocationAlignment,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_AllocateOp_1183(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = AllocateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<AllocateOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Word64_f2fa(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, AllocateOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f2efc(operation as *const FixedArityOperationT<1, AllocateOp>, ExplicitTruncationReducer_14fc_ReduceOperation_184_fdf3_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_118_d63e(this: *mut Self, args: ArgumentsLengthOp_Kind, args_2: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ArgumentsLengthOp_Kind_i32(&raw mut (*this).storage_, args, args_2);
        let reps = ArgumentsLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ArgumentsLengthOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_i32_Kind_i32_const_147_4df5d(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ArgumentsLengthOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_68e4c(operation as *const FixedArityOperationT<0, ArgumentsLengthOp>, ExplicitTruncationReducer_14fc_ReduceOperation_118_d63e_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_109_07db(
        this: *mut Self,
        args: V<Any>,
        args_2: V<WordWithBits<64>>,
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
        let inputs = OperationT::<AtomicRMWOp>::turboshaft_inputs_127e0(operation as *mut OperationT<AtomicRMWOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Any_V_Word64_c00e(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        AtomicRMWOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_109_07db_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_110_a677(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: OptionalV<WordWithBits<64>>,
        args_3: OptionalV<WordWithBits<32>>,
        args_4: OptionalV<WordWithBits<32>>,
        args_5: OptionalV<WordWithBits<32>>,
        args_6: OptionalV<WordWithBits<32>>,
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
        let inputs =
            OperationT::<AtomicWord32PairOp>::turboshaft_inputs_f8838(operation as *mut OperationT<AtomicWord32PairOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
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
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: V<EagerFrameState>,
        args_4: BigIntBinopOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_BigIntBinopOp_b646(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = BigIntBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<BigIntBinopOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_BigInt_70e6(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, BigIntBinopOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a91a0(operation as *const FixedArityOperationT<3, BigIntBinopOp>, ExplicitTruncationReducer_14fc_ReduceOperation_119_79a1_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_120_053d(
        this: *mut Self,
        args: V<BigInt>,
        args_2: V<BigInt>,
        args_3: BigIntComparisonOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_6d09(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = BigIntComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<BigIntComparisonOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_BigInt_V_BigInt_Kind_V_BigInt_V_BigInt_Kind_const_147_f9cc0(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, BigIntComparisonOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b3e1b(operation as *const FixedArityOperationT<2, BigIntComparisonOp>, ExplicitTruncationReducer_14fc_ReduceOperation_120_053d_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_121_52b5(this: *mut Self, args: V<BigInt>, args_2: BigIntUnaryOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_BigIntUnaryOp_V_BigInt_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = BigIntUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<BigIntUnaryOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_BigInt_Kind_V_BigInt_Kind_const_147_baa4d(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, BigIntUnaryOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b5ae9(operation as *const FixedArityOperationT<1, BigIntUnaryOp>, ExplicitTruncationReducer_14fc_ReduceOperation_121_52b5_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_78_09fb(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e537(&raw mut (*this).storage_, args, args_2);
        let reps = BitcastWord32PairToFloat64Op::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<BitcastWord32PairToFloat64Op>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word32_V_Word32_V_Word32_V_Word32_const_147_57b11(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, BitcastWord32PairToFloat64Op>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_3b45b(operation as *const FixedArityOperationT<2, BitcastWord32PairToFloat64Op>, ExplicitTruncationReducer_14fc_ReduceOperation_78_09fb_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_5_e5cc(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: *mut Block,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_BranchOp_c239(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = BranchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<BranchOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceBranchContinuation_e02ab::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).Reduce_V_Word32_e99f(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, BranchOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_e76eb(operation as *const FixedArityOperationT<1, BranchOp>, ExplicitTruncationReducer_14fc_ReduceOperation_5_e5cc_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_102_31cc(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_d161b<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CallOp_0adb(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = CallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<CallOp>::turboshaft_inputs_f45e5(operation as *mut OperationT<CallOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).Reduce_V_CallTarget_9ddb(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        CallOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_102_31cc_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_103_dac3(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CatchBlockBeginOp(&raw mut (*this).storage_);
        let reps = CatchBlockBeginOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<CatchBlockBeginOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_147_a4c01()
            .base;
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, CatchBlockBeginOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_d357f(operation as *const FixedArityOperationT<0, CatchBlockBeginOp>, ExplicitTruncationReducer_14fc_ReduceOperation_103_dac3_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_T_Kind_Assumption_FloatRepresentation_FloatRepr<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Floa_a6545::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ChangeOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_T_Kind_Assumption_FloatRepresentation_FloatRepr_80a0d::<N>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ChangeOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_7186d::<
            FloatWithBits<N>,
            FloatRepresentation,
            FloatRepresentation,
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b::<
                76,
                turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
                V<FloatWithBits<N>>,
                ChangeOp_Kind,
                ChangeOp_Assumption,
                FloatRepresentation,
                FloatRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_T_Kind_Assumption_FloatRepresentation_WordRepre<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: FloatRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Floa_ba9ad::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ChangeOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_T_Kind_Assumption_FloatRepresentation_WordRepre_d6411::<N>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ChangeOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_7186d::<
            FloatWithBits<N>,
            FloatRepresentation,
            WordRepresentation,
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b::<
                76,
                turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
                V<FloatWithBits<N>>,
                ChangeOp_Kind,
                ChangeOp_Assumption,
                FloatRepresentation,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_T_Kind_Assumption_WordRepresentation_FloatRepre<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Word_87bb9::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ChangeOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_T_Kind_Assumption_WordRepresentation_FloatRepre_289e3::<N>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ChangeOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_7186d::<
            WordWithBits<N>,
            WordRepresentation,
            FloatRepresentation,
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b::<
                76,
                turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
                V<WordWithBits<N>>,
                ChangeOp_Kind,
                ChangeOp_Assumption,
                WordRepresentation,
                FloatRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_T_Kind_Assumption_WordRepresentation_WordRepres<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: WordRepresentation,
        args_5: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_Assumption_Word_1c6bb::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
        );
        let reps = ChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ChangeOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_T_Kind_Assumption_WordRepresentation_WordRepres_575b1::<N>(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ChangeOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_7186d::<
            WordWithBits<N>,
            WordRepresentation,
            WordRepresentation,
        >(
            operation as *const FixedArityOperationT<1, ChangeOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b::<
                76,
                turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
                V<WordWithBits<N>>,
                ChangeOp_Kind,
                ChangeOp_Assumption,
                WordRepresentation,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_133_51e1(
        this: *mut Self,
        args: V_Untagged,
        args_2: V<EagerFrameState>,
        args_3: ChangeOrDeoptOp_Kind,
        args_4: CheckForMinusZeroMode,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_ChangeOrDeoptOp_8a11(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ChangeOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ChangeOrDeoptOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Untagged_64b2(args, args_2, args_3, args_4, args_5)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ChangeOrDeoptOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a0072(operation as *const FixedArityOperationT<2, ChangeOrDeoptOp>, ExplicitTruncationReducer_14fc_ReduceOperation_133_51e1_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_124_a671(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<EagerFrameState>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_17d9(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = CheckEqualsInternalizedStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<CheckEqualsInternalizedStringOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Object_49b8(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, CheckEqualsInternalizedStringOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_2a50e(operation as *const FixedArityOperationT<3, CheckEqualsInternalizedStringOp>, ExplicitTruncationReducer_14fc_ReduceOperation_124_a671_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_125_62ae(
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
        let operation =
            CreateOperation_5b57(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = CheckHomomorphicOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<CheckHomomorphicOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_HeapObject_cb16(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, CheckHomomorphicOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b9014(operation as *const FixedArityOperationT<2, CheckHomomorphicOp>, ExplicitTruncationReducer_14fc_ReduceOperation_125_62ae_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_126_d9ee(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<EagerFrameState>,
        args_3: OptionalV<Map>,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_CheckMapsOp_ccb6(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = CheckMapsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<CheckMapsOp>::turboshaft_inputs_a7f59(operation as *mut OperationT<CheckMapsOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_HeapObject_857a(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        CheckMapsOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_126_d9ee_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<CheckTurboshaftTypeOfOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_OpIndex_14b7(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, CheckTurboshaftTypeOfOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_28a9c(operation as *const FixedArityOperationT<1, CheckTurboshaftTypeOfOp>, ExplicitTruncationReducer_14fc_ReduceOperation_175_7f0c_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_122_bf39(
        this: *mut Self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CheckedClosureOp_faee(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = CheckedClosureOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<CheckedClosureOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Object_14be(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, CheckedClosureOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a87be(operation as *const FixedArityOperationT<2, CheckedClosureOp>, ExplicitTruncationReducer_14fc_ReduceOperation_122_bf39_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_112_2813(this: *mut Self, args: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CommentOp_const_i8_ptr(&raw mut (*this).storage_, args);
        let reps = CommentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<CommentOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_i8_ptr_i8_ptr_const_147_4c3cd(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, CommentOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_54910(operation as *const FixedArityOperationT<0, CommentOp>, ExplicitTruncationReducer_14fc_ReduceOperation_112_2813_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_127_c6df(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: OptionalV<Map>,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_CompareMapsOp_acaa(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = CompareMapsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<CompareMapsOp>::turboshaft_inputs_f9215(operation as *mut OperationT<CompareMapsOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_HeapObject_edbc(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        CompareMapsOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_127_c6df_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<ComparisonOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_OpIndex_OpIndex_ba1b(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ComparisonOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_18e41::<
            OpIndex,
            RegisterRepresentation,
        >(
            operation as *const FixedArityOperationT<2, ComparisonOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_75_6e30_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_T_T_Kind_FloatRepresentation_27_edaf7<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: V<FloatWithBits<N>>,
        args_3: ComparisonOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_FloatRepresen_06481::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ComparisonOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_T_Kind_FloatRepresentation_const_147_53a0d::<N>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ComparisonOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_18e41::<
            V<FloatWithBits<N>>,
            FloatRepresentation,
        >(
            operation as *const FixedArityOperationT<2, ComparisonOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65::<
                75,
                turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                ComparisonOp_Kind,
                FloatRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_T_T_Kind_WordRepresentation_27_2b3d1<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: ComparisonOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_WordRepresent_755a7::<
            WordWithBits<N>,
        >(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ComparisonOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_T_Kind_WordRepresentation_const_147_4b7ab::<N>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ComparisonOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_18e41::<
            V<WordWithBits<N>>,
            WordRepresentation,
        >(
            operation as *const FixedArityOperationT<2, ComparisonOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65::<
                75,
                turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                ComparisonOp_Kind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_6dfc(this: *mut Self, args: ConstantOp_Kind, args_2: usize) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_usize(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_usize_Kind_usize_const_147_fbaa2(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_0029f::<usize>(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_82_6dfc_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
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
        let inputs = OperationT::<ConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_ExternalReference_Kind_ExternalReference_const_147_a0b74(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_0029f::<
            ExternalReference,
        >(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_82_efd1_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_e37d(this: *mut Self, args: ConstantOp_Kind, args_2: Float32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_Float32(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_Float32_Kind_Float32_const_147_c2c06(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_0029f::<Float32>(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_82_e37d_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_c6d0(this: *mut Self, args: ConstantOp_Kind, args_2: Float64) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_Float64(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_Float64_Kind_Float64_const_147_98df0(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_0029f::<Float64>(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_82_c6d0_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_1a8d(
        this: *mut Self,
        args: ConstantOp_Kind,
        args_2: Handle<HeapObject>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_c8bb(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_Handle_HeapObject_Kind_Handle_HeapObject_const_147_62c13(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_0029f::<
            Handle<HeapObject>,
        >(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_82_1a8d_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_82_f699(this: *mut Self, args: ConstantOp_Kind, args_2: Tagged_Smi) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConstantOp_Kind_Tagged_Smi(&raw mut (*this).storage_, args, args_2);
        let reps = ConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_Tagged_Smi_Kind_Tagged_Smi_const_147_0859c(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_0029f::<Tagged_Smi>(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_82_f699_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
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
        let inputs = OperationT::<ConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_Storage_Kind_Storage_const_147_6b55e(args, args_2);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_0029f::<
            ConstantOp_Storage,
        >(
            operation as *const FixedArityOperationT<0, ConstantOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_82_c18d_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_134_e5b6(
        this: *mut Self,
        args: V<Object>,
        args_2: ConvertOp_Kind,
        args_3: ConvertOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ConvertOp_V_Object_Kind_Kind(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ConvertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConvertOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_Kind_Kind_V_Object_Kind_Kind_const_147_c7de2(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ConvertOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_045a1(operation as *const FixedArityOperationT<1, ConvertOp>, ExplicitTruncationReducer_14fc_ReduceOperation_134_e5b6_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_135_d366(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: V<Context>,
        args_3: V<JSGlobalProxy>,
        args_4: ConvertReceiverMode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ef3f(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ConvertJSPrimitiveToObjectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<ConvertJSPrimitiveToObjectOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_JSPrimitive_c442(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, ConvertJSPrimitiveToObjectOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_13ee1(operation as *const FixedArityOperationT<3, ConvertJSPrimitiveToObjectOp>, ExplicitTruncationReducer_14fc_ReduceOperation_135_d366_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_136_1771(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_57bb(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ConvertJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<ConvertJSPrimitiveToUntaggedOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_JSPrimitive_1a40(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ConvertJSPrimitiveToUntaggedOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_30fd6(operation as *const FixedArityOperationT<1, ConvertJSPrimitiveToUntaggedOp>, ExplicitTruncationReducer_14fc_ReduceOperation_136_1771_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_137_8041(
        this: *mut Self,
        args: V<Object>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        args_5: CheckForMinusZeroMode,
        args_6: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_13bd(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = ConvertJSPrimitiveToUntaggedOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConvertJSPrimitiveToUntaggedOrDeoptOp>::turboshaft_inputs_d5d49(
            &raw mut (*operation).base.base,
        );
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Object_d949(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b9b8b(operation as *const FixedArityOperationT<2, ConvertJSPrimitiveToUntaggedOrDeoptOp>, ExplicitTruncationReducer_14fc_ReduceOperation_137_8041_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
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
        let inputs =
            OperationT::<ConvertUntaggedToJSPrimitiveOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Untagged_2262(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ConvertUntaggedToJSPrimitiveOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f22b2(operation as *const FixedArityOperationT<1, ConvertUntaggedToJSPrimitiveOp>, ExplicitTruncationReducer_14fc_ReduceOperation_138_a909_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_139_19de(
        this: *mut Self,
        args: V<Word>,
        args_2: V<EagerFrameState>,
        args_3: RegisterRepresentation,
        args_4: ConvertWordToSmiOrDeoptOp_InputInterpretation,
        args_5: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e9e2(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = ConvertWordToSmiOrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ConvertWordToSmiOrDeoptOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Word_5335(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ConvertWordToSmiOrDeoptOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_2b903(operation as *const FixedArityOperationT<2, ConvertWordToSmiOrDeoptOp>, ExplicitTruncationReducer_14fc_ReduceOperation_139_19de_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_107_ReduceDebugBreakContinuation(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_DebugBreakOp(&raw mut (*this).storage_);
        let reps = DebugBreakOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<DebugBreakOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_147_8b1f3();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, DebugBreakOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_49c53(operation as *const FixedArityOperationT<0, DebugBreakOp>, ExplicitTruncationReducer_14fc_ReduceOperation_107_ReduceDebugBreakContinuation_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_7_1be4(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_DeoptimizeOp_e73a(&raw mut (*this).storage_, args, args_2);
        let reps = DeoptimizeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<DeoptimizeOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_4a12(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, DeoptimizeOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_81eb8(operation as *const FixedArityOperationT<1, DeoptimizeOp>, ExplicitTruncationReducer_14fc_ReduceOperation_7_1be4_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_93_a8c3(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<EagerFrameState>,
        args_3: bool,
        args_4: *const DeoptimizeParameters,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_DeoptimizeIfOp_976d(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = DeoptimizeIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<DeoptimizeIfOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Word32_f548(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, DeoptimizeIfOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f5a24(operation as *const FixedArityOperationT<2, DeoptimizeIfOp>, ExplicitTruncationReducer_14fc_ReduceOperation_93_a8c3_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_142_4bce(
        this: *mut Self,
        args: V<JSArray>,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_205f(&raw mut (*this).storage_, args, args_2);
        let reps = DoubleArrayMinMaxOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<DoubleArrayMinMaxOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_JSArray_Kind_V_JSArray_Kind_const_147_54387(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, DoubleArrayMinMaxOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_8b529(operation as *const FixedArityOperationT<1, DoubleArrayMinMaxOp>, ExplicitTruncationReducer_14fc_ReduceOperation_142_4bce_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_143_7fed(this: *mut Self, args: V<Object>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_9623(&raw mut (*this).storage_, args, args_2);
        let reps = EnsureWritableFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<EnsureWritableFastElementsOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_V_Object_V_Object_V_Object_const_147_f14b9(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, EnsureWritableFastElementsOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_fae87(operation as *const FixedArityOperationT<2, EnsureWritableFastElementsOp>, ExplicitTruncationReducer_14fc_ReduceOperation_143_7fed_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_144_1a38(
        this: *mut Self,
        args: V<LazyFrameState>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: base_Vector_d161b<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: base_Vector_d161b<RegisterRepresentation>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_FastApiCallOp_233e(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = FastApiCallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<FastApiCallOp>::turboshaft_inputs_8ef69(operation as *mut OperationT<FastApiCallOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_LazyFrameState_38c7(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FastApiCallOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_144_1a38_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_145_2806(
        this: *mut Self,
        args: V<Object>,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_b381(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FindOrderedHashEntryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<FindOrderedHashEntryOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_OpIndex_Kind_V_Object_OpIndex_Kind_const_147_fb54b(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, FindOrderedHashEntryOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_87460(operation as *const FixedArityOperationT<2, FindOrderedHashEntryOp>, ExplicitTruncationReducer_14fc_ReduceOperation_145_2806_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_131_4d06(
        this: *mut Self,
        args: V<FloatWithBits<64>>,
        args_2: V<FloatWithBits<64>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_622b(&raw mut (*this).storage_, args, args_2);
        let reps = Float64SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Float64SameValueOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Float64_V_Float64_V_Float64_V_Float64_const_147_23ac4(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, Float64SameValueOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a197c(operation as *const FixedArityOperationT<2, Float64SameValueOp>, ExplicitTruncationReducer_14fc_ReduceOperation_131_4d06_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_T_T_Kind_FloatRepresentation_27_09471<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: V<FloatWithBits<N>>,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_FloatRepresen_55d37::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = FloatBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<FloatBinopOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_T_Kind_FloatRepresentation_const_147_2c913::<N>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, FloatBinopOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_e51c1::<N>(
            operation as *const FixedArityOperationT<2, FloatBinopOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65::<
                65,
                turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41<SimplifiedOptimizationReducer_52fc>,
                V<FloatWithBits<N>>,
                V<FloatWithBits<N>>,
                FloatBinopOp_Kind,
                FloatRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_128_330d(
        this: *mut Self,
        args: V<Float>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FloatIsOp_6e65(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FloatIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<FloatIsOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Float_3aa8(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, FloatIsOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a89e6(operation as *const FixedArityOperationT<1, FloatIsOp>, ExplicitTruncationReducer_14fc_ReduceOperation_128_330d_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_FloatRepresentation<const N: usize>(
        this: *mut Self,
        args: V<FloatWithBits<N>>,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FloatRepresentation::<N>(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FloatUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<FloatUnaryOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_Kind_FloatRepresentation_const_147_d76eb::<N>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, FloatUnaryOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_135df::<N>(
            operation as *const FixedArityOperationT<1, FloatUnaryOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5::<
                73,
                turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5<SimplifiedOptimizationReducer_52fc>,
                V<FloatWithBits<N>>,
                FloatUnaryOp_Kind,
                FloatRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_92_c2bb(this: *mut Self, args: FrameConstantOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FrameConstantOp_Kind(&raw mut (*this).storage_, args);
        let reps = FrameConstantOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<FrameConstantOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Kind_Kind_const_147_c524c(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, FrameConstantOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_730e2(operation as *const FixedArityOperationT<0, FrameConstantOp>, ExplicitTruncationReducer_14fc_ReduceOperation_92_c2bb_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_101_f446(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_FrameStateOp_de82(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = FrameStateOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<FrameStateOp>::turboshaft_inputs_827e9(operation as *mut OperationT<FrameStateOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_02c1(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FrameStateOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_101_f446_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_116_0c5c(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_b538(&raw mut (*this).storage_);
        let reps = GetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<GetContinuationPreservedEmbedderDataOp>::turboshaft_inputs_a7de1(
            &raw mut (*operation).base.base,
        );
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_147_0fb32();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, GetContinuationPreservedEmbedderDataOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_cac2d(operation as *const FixedArityOperationT<0, GetContinuationPreservedEmbedderDataOp>, ExplicitTruncationReducer_14fc_ReduceOperation_116_0c5c_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_1_6639(this: *mut Self, args: *mut Block, args_2: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_GotoOp_Block_ptr_bool(&raw mut (*this).storage_, args, args_2);
        let reps = GotoOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<GotoOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceGotoContinuation_8c871::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_Block_ptr_bool_Block_ptr_bool_const_147_dc042(args, args_2).base;
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, GotoOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b5967(operation as *const FixedArityOperationT<0, GotoOp>, ExplicitTruncationReducer_14fc_ReduceOperation_1_6639_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_186_71e6(
        this: *mut Self,
        args: V<Context>,
        args_2: OptionalV<LazyFrameState>,
        args_3: JSStackCheckOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_JSStackCheckOp_adf9(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = JSStackCheckOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<JSStackCheckOp>::turboshaft_inputs_5412e(operation as *mut OperationT<JSStackCheckOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Context_4ce7(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        JSStackCheckOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_186_71e6_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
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
        let inputs = OperationT::<LoadOp>::turboshaft_inputs_63ff3(operation as *mut OperationT<LoadOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_1168(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        LoadOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_84_6cc6_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_147_cfbe(
        this: *mut Self,
        args: V<Object>,
        args_2: V<WordWithBits<64>>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<32>>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_3f87(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = LoadDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadDataViewElementOp>::turboshaft_inputs_4f1e3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Object_de76(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<4, LoadDataViewElementOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_da987(operation as *const FixedArityOperationT<4, LoadDataViewElementOp>, ExplicitTruncationReducer_14fc_ReduceOperation_147_cfbe_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_183_22ac(
        this: *mut Self,
        args: V<JSReceiver>,
        args_2: V<Object>,
        args_3: V<Context>,
        args_4: V<LazyFrameState>,
        args_5: usize,
        args_6: NameRef,
        args_7: FeedbackSource,
        args_8: bool,
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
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
        let inputs = OperationT::<LoadDictionaryFieldOp>::turboshaft_inputs_4f1e3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_JSReceiver_d628(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<4, LoadDictionaryFieldOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_099aa(operation as *const FixedArityOperationT<4, LoadDictionaryFieldOp>, ExplicitTruncationReducer_14fc_ReduceOperation_183_22ac_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_187_850f(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: ExternalPointerTag,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_f2cf(&raw mut (*this).storage_, args, args_2);
        let reps = LoadExternalPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadExternalPointerOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word32_ExternalPointerTag_V_Word32_ExternalPointerTag_const_147_2207b(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, LoadExternalPointerOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_ba066(operation as *const FixedArityOperationT<1, LoadExternalPointerOp>, ExplicitTruncationReducer_14fc_ReduceOperation_187_850f_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_148_8f49(this: *mut Self, args: V<Object>, args_2: V<WordWithBits<32>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_cd7a(&raw mut (*this).storage_, args, args_2);
        let reps = LoadFieldByIndexOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadFieldByIndexOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_V_Word32_V_Object_V_Word32_const_147_4d87f(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, LoadFieldByIndexOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a7653(operation as *const FixedArityOperationT<2, LoadFieldByIndexOp>, ExplicitTruncationReducer_14fc_ReduceOperation_148_8f49_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_149_d44c(this: *mut Self, args: V<WordWithBits<64>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_LoadMessageOp_V_Word64(&raw mut (*this).storage_, args);
        let reps = LoadMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadMessageOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word64_V_Word64_const_147_7f785(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, LoadMessageOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_e557f(operation as *const FixedArityOperationT<1, LoadMessageOp>, ExplicitTruncationReducer_14fc_ReduceOperation_149_d44c_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_83_ff42(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_LoadRootRegisterOp(&raw mut (*this).storage_);
        let reps = LoadRootRegisterOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadRootRegisterOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_147_8d07d();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, LoadRootRegisterOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_fd70e(operation as *const FixedArityOperationT<0, LoadRootRegisterOp>, ExplicitTruncationReducer_14fc_ReduceOperation_83_ff42_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_150_1f64(this: *mut Self, args: V<Object>, args_2: V<WordWithBits<64>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_65b1(&raw mut (*this).storage_, args, args_2);
        let reps = LoadStackArgumentOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadStackArgumentOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_V_Word64_V_Object_V_Word64_const_147_28bbf(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, LoadStackArgumentOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_c0fd7(operation as *const FixedArityOperationT<2, LoadStackArgumentOp>, ExplicitTruncationReducer_14fc_ReduceOperation_150_1f64_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_95_b155(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_LoadStackPointerOp(&raw mut (*this).storage_);
        let reps = LoadStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadStackPointerOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_147_323c5();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, LoadStackPointerOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b9914(operation as *const FixedArityOperationT<0, LoadStackPointerOp>, ExplicitTruncationReducer_14fc_ReduceOperation_95_b155_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_85_3697(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<WordWithBits<64>>,
        args_3: LoadOp_Kind,
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_3a4f(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = LoadTrustedPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadTrustedPointerOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_HeapObject_9ec3(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, LoadTrustedPointerOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_82f14(operation as *const FixedArityOperationT<2, LoadTrustedPointerOp>, ExplicitTruncationReducer_14fc_ReduceOperation_85_3697_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_151_436e(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<64>>,
        args_5: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_a2bc(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = LoadTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<LoadTypedElementOp>::turboshaft_inputs_4f1e3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_OpIndex_V_Object_0400(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<4, LoadTypedElementOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_d1029(operation as *const FixedArityOperationT<4, LoadTypedElementOp>, ExplicitTruncationReducer_14fc_ReduceOperation_151_436e_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_185_bd9b(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_MajorGCForCompilerTestingOp(&raw mut (*this).storage_);
        let reps = MajorGCForCompilerTestingOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<MajorGCForCompilerTestingOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_147_6534c();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, MajorGCForCompilerTestingOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_5d9a2(operation as *const FixedArityOperationT<0, MajorGCForCompilerTestingOp>, ExplicitTruncationReducer_14fc_ReduceOperation_185_bd9b_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_105_da76(this: *mut Self, args: base_Vector_d161b<V<Any>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_MakeTupleOp_Vector_const_V_Any(&raw mut (*this).storage_, args);
        let reps = MakeTupleOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<MakeTupleOp>::turboshaft_inputs_8ef14(operation as *mut OperationT<MakeTupleOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_Vector_const_V_Any_Vector_const_V_Any_const_147_f25d5(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        MakeTupleOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_105_da76_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_155_3738(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: V<WordWithBits<32>>,
        args_4: V<WordWithBits<32>>,
        args_5: V<EagerFrameState>,
        args_6: GrowFastElementsMode,
        args_7: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_8661(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = MaybeGrowFastElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<MaybeGrowFastElementsOp>::turboshaft_inputs_3d8c7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Object_4caf(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<5, MaybeGrowFastElementsOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_e2d74(operation as *const FixedArityOperationT<5, MaybeGrowFastElementsOp>, ExplicitTruncationReducer_14fc_ReduceOperation_155_3738_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_111_143f(this: *mut Self, args: AtomicMemoryOrder) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_MemoryBarrierOp_372a(&raw mut (*this).storage_, args);
        let reps = MemoryBarrierOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<MemoryBarrierOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_AtomicMemoryOrder_AtomicMemoryOrder_const_147_5ad08(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, MemoryBarrierOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_3903e(operation as *const FixedArityOperationT<0, MemoryBarrierOp>, ExplicitTruncationReducer_14fc_ReduceOperation_111_143f_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_156_48f0(
        this: *mut Self,
        args: V<Smi>,
        args_2: CreateArgumentsType,
        args_3: i32,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_febc(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = NewArgumentsElementsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<NewArgumentsElementsOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Smi_CreateArgumentsType_i32_V_Smi_CreateArgumentsType_i32_const_147_f2cec(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, NewArgumentsElementsOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_d63f5(operation as *const FixedArityOperationT<1, NewArgumentsElementsOp>, ExplicitTruncationReducer_14fc_ReduceOperation_156_48f0_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_157_3e54(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: NewArrayOp_Kind,
        args_3: AllocationType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_NewArrayOp_d312(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = NewArrayOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<NewArrayOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word64_Kind_AllocationType_V_Word64_Kind_AllocationType_const_147_71be2(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, NewArrayOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_14964(operation as *const FixedArityOperationT<1, NewArrayOp>, ExplicitTruncationReducer_14fc_ReduceOperation_157_3e54_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_170_5236(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<String_>,
        args_3: V<String_>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_NewConsStringOp_1f10(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = NewConsStringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<NewConsStringOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word32_V_String__V_String__V_Word32_V_String__V_String__const_147_4412d(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, NewConsStringOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_99e14(operation as *const FixedArityOperationT<3, NewConsStringOp>, ExplicitTruncationReducer_14fc_ReduceOperation_170_5236_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_129_0284(
        this: *mut Self,
        args: V<Object>,
        args_2: ObjectIsOp_Kind,
        args_3: ObjectIsOp_InputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ObjectIsOp_c965(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ObjectIsOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ObjectIsOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_Kind_InputAssumptions_V_Object_Kind_InputAssumptions_const_147_5dee6(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ObjectIsOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_b18b4(operation as *const FixedArityOperationT<1, ObjectIsOp>, ExplicitTruncationReducer_14fc_ReduceOperation_129_0284_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_130_d390(
        this: *mut Self,
        args: V<Object>,
        args_2: NumericKind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_60ad(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ObjectIsNumericValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ObjectIsNumericValueOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Object_97a5(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ObjectIsNumericValueOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_d7325(operation as *const FixedArityOperationT<1, ObjectIsNumericValueOp>, ExplicitTruncationReducer_14fc_ReduceOperation_130_d390_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_89_8e27(this: *mut Self, args: i32) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_OsrValueOp_i32(&raw mut (*this).storage_, args);
        let reps = OsrValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<OsrValueOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_i32_i32_const_147_0c271(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, OsrValueOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a9061(operation as *const FixedArityOperationT<0, OsrValueOp>, ExplicitTruncationReducer_14fc_ReduceOperation_89_8e27_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_T_T_Kind_WordRepresentation_27_1addd<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_WordRepresent_07a87::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = OverflowCheckedBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<OverflowCheckedBinopOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_T_Kind_WordRepresentation_const_147_d2985::<N>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, OverflowCheckedBinopOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_46b6b::<
            N,
        >(
            operation as *const FixedArityOperationT<2, OverflowCheckedBinopOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65::<
                70,
                turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d<
                    SimplifiedOptimizationReducer_52fc,
                >,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                OverflowCheckedBinopOp_Kind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_T_Kind_WordRepresentation_27_d543b<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_WordRepresentat_c5409::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
        );
        let reps = OverflowCheckedUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<OverflowCheckedUnaryOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_Kind_WordRepresentation_const_147_31921::<N>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, OverflowCheckedUnaryOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_bb9df::<
            N,
        >(
            operation as *const FixedArityOperationT<1, OverflowCheckedUnaryOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5::<
                72,
                turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db<
                    SimplifiedOptimizationReducer_52fc,
                >,
                V<WordWithBits<N>>,
                OverflowCheckedUnaryOp_Kind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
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
        let inputs = OperationT::<ParameterOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_i32_034e(args, args_2, args_3);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, ParameterOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_6950a(operation as *const FixedArityOperationT<0, ParameterOp>, ExplicitTruncationReducer_14fc_ReduceOperation_88_68dd_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_81_1f86(this: *mut Self, args: OpIndex, args_2: RegisterRepresentation) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_PendingLoopPhiOp_c24f(&raw mut (*this).storage_, args, args_2);
        let reps = PendingLoopPhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<PendingLoopPhiOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_const_147_743a5(
                args, args_2,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, PendingLoopPhiOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_98f62(operation as *const FixedArityOperationT<1, PendingLoopPhiOp>, ExplicitTruncationReducer_14fc_ReduceOperation_81_1f86_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_100_fd17(
        this: *mut Self,
        args: base_Vector_d161b<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_PhiOp_0e1b(&raw mut (*this).storage_, args, args_2);
        let reps = PhiOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<PhiOp>::turboshaft_inputs_bd213(operation as *mut OperationT<PhiOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).Reduce_5545(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        PhiOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_100_fd17_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_177_363a(
        this: *mut Self,
        args: V<EagerFrameState>,
        args_2: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_PrepareForLoopOp_49dc(&raw mut (*this).storage_, args, args_2);
        let reps = PrepareForLoopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<PrepareForLoopOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_EagerFrameState_FeedbackSource_V_EagerFrameState_FeedbackSource_const_147_c907e(
                args, args_2,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, PrepareForLoopOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_8bffd(operation as *const FixedArityOperationT<1, PrepareForLoopOp>, ExplicitTruncationReducer_14fc_ReduceOperation_177_363a_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_106_8ae0(
        this: *mut Self,
        args: V<Any>,
        args_2: u16,
        args_3: RegisterRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ProjectionOp_038f(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = ProjectionOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ProjectionOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Any_u16_RegisterRepresentation_V_Any_u16_RegisterRepresentation_const_147_6529b(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, ProjectionOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_ac871(operation as *const FixedArityOperationT<1, ProjectionOp>, ExplicitTruncationReducer_14fc_ReduceOperation_106_8ae0_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_87_d073(this: *mut Self, args: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_RetainOp_V_Object(&raw mut (*this).storage_, args);
        let reps = RetainOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<RetainOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_V_Object_V_Object_const_147_b3231(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, RetainOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_0f94e(operation as *const FixedArityOperationT<1, RetainOp>, ExplicitTruncationReducer_14fc_ReduceOperation_87_d073_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_4_8dd2(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: base_Vector_d161b<OpIndex>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ReturnOp_08ff(&raw mut (*this).storage_, args, args_2);
        let reps = ReturnOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ReturnOp>::turboshaft_inputs_d2097(operation as *mut OperationT<ReturnOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_V_Word32_Vector_const_OpIndex_V_Word32_Vector_const_OpIndex_const_147_d6786(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        ReturnOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_4_8dd2_Lambda { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_18_9dd6(this: *mut Self, args: V<FixedArray>, args_2: ModuleTypeIndex) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_RttCanonOp_e8bd(&raw mut (*this).storage_, args, args_2);
        let reps = RttCanonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<RttCanonOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_FixedArray_ModuleTypeIndex_V_FixedArray_ModuleTypeIndex_const_147_2b48f(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, RttCanonOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_36fc7(operation as *const FixedArityOperationT<1, RttCanonOp>, ExplicitTruncationReducer_14fc_ReduceOperation_18_9dd6_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_158_27de(this: *mut Self, args: AbortReason) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_RuntimeAbortOp_AbortReason(&raw mut (*this).storage_, args);
        let reps = RuntimeAbortOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<RuntimeAbortOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_AbortReason_AbortReason_const_147_51c2c(args);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, RuntimeAbortOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_9a518(operation as *const FixedArityOperationT<0, RuntimeAbortOp>, ExplicitTruncationReducer_14fc_ReduceOperation_158_27de_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_132_066b(
        this: *mut Self,
        args: V<Object>,
        args_2: V<Object>,
        args_3: SameValueOp_Mode,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SameValueOp_c1b4(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = SameValueOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<SameValueOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_V_Object_Mode_V_Object_V_Object_Mode_const_147_174e5(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, SameValueOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_921c4(operation as *const FixedArityOperationT<2, SameValueOp>, ExplicitTruncationReducer_14fc_ReduceOperation_132_066b_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_V_Word32_T_T_RegisterRepresentation_BranchHint_<T: Copy, U: Copy>(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<T>,
        args_3: V<U>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SmallVector_usize_32_ref_V_Word32_T_T_RegisterR::<T, U>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
        );
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<SelectOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_V_Word32_T_T_RegisterRepresentation_BranchHint__790d5::<T, U>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, SelectOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_19833::<T, U>(
            operation as *const FixedArityOperationT<3, SelectOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d::<
                80,
                turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79<SimplifiedOptimizationReducer_52fc>,
                V<WordWithBits<32>>,
                V<T>,
                V<U>,
                RegisterRepresentation,
                BranchHint,
                SelectOp_Implementation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_80_a4e2(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<Any>,
        args_3: V<Any>,
        args_4: RegisterRepresentation,
        args_5: BranchHint,
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_SelectOp_3491(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = SelectOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<SelectOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_V_Word32_T_T_RegisterRepresentation_BranchHint__790d5::<Any, Any>(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, SelectOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_19833::<Any, Any>(
            operation as *const FixedArityOperationT<3, SelectOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_80_a4e2_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_117_7247(this: *mut Self, args: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_bd7f(&raw mut (*this).storage_, args);
        let reps = SetContinuationPreservedEmbedderDataOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<SetContinuationPreservedEmbedderDataOp>::turboshaft_inputs_ade39(
            &raw mut (*operation).base.base,
        );
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Object_V_Object_const_147_43c8e(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, SetContinuationPreservedEmbedderDataOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_5593d(operation as *const FixedArityOperationT<1, SetContinuationPreservedEmbedderDataOp>, ExplicitTruncationReducer_14fc_ReduceOperation_117_7247_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_96_5081(this: *mut Self, args: V<WordWithBits<64>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SetStackPointerOp_V_Word64(&raw mut (*this).storage_, args);
        let reps = SetStackPointerOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<SetStackPointerOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word64_V_Word64_const_147_0a784(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, SetStackPointerOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_7d433(operation as *const FixedArityOperationT<1, SetStackPointerOp>, ExplicitTruncationReducer_14fc_ReduceOperation_96_5081_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_74_305a(
        this: *mut Self,
        args: V<Word>,
        args_2: V<WordWithBits<32>>,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ShiftOp_V_Word_d2fd(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ShiftOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_T_V_Word32_Kind_WordRepresentation_const_147_25247::<Word>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ShiftOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_faa51::<Word>(
            operation as *const FixedArityOperationT<2, ShiftOp>,
            ExplicitTruncationReducer_14fc_ReduceOperation_74_305a_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_T_V_Word32_Kind_WordRepresentation_27<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<32>>,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SmallVector_usize_32_ref_T_V_Word32_Kind_WordRe::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<ShiftOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_T_V_Word32_Kind_WordRepresentation_const_147_25247::<WordWithBits<N>>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, ShiftOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_faa51::<
            WordWithBits<N>,
        >(
            operation as *const FixedArityOperationT<2, ShiftOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65::<
                74,
                turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627<SimplifiedOptimizationReducer_52fc>,
                V<WordWithBits<N>>,
                V<WordWithBits<32>>,
                ShiftOp_Kind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_38_3905(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<128>>,
        args_3: Simd128BinopOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128BinopOp_fdc3(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = Simd128BinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128BinopOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Simd128_V_Simd128_Kind_V_Simd128_V_Simd128_Kind_const_147_669ff(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, Simd128BinopOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_5c349(operation as *const FixedArityOperationT<2, Simd128BinopOp>, ExplicitTruncationReducer_14fc_ReduceOperation_38_3905_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_45_4112(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128ExtractLaneOp_Kind,
        args_3: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_b11a(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = Simd128ExtractLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128ExtractLaneOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Simd128_Kind_u8_V_Simd128_Kind_u8_const_147_98034(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, Simd128ExtractLaneOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_bb556(operation as *const FixedArityOperationT<1, Simd128ExtractLaneOp>, ExplicitTruncationReducer_14fc_ReduceOperation_45_4112_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_46_b532(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<Any>,
        args_3: Simd128ReplaceLaneOp_Kind,
        args_4: u8,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_6102(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = Simd128ReplaceLaneOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128ReplaceLaneOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Simd128_V_Any_Kind_u8_V_Simd128_V_Any_Kind_u8_const_147_170d0(
                args, args_2, args_3, args_4,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, Simd128ReplaceLaneOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f5704(operation as *const FixedArityOperationT<2, Simd128ReplaceLaneOp>, ExplicitTruncationReducer_14fc_ReduceOperation_46_b532_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_41_ddf5(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<32>>,
        args_3: Simd128ShiftOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128ShiftOp_49fd(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = Simd128ShiftOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128ShiftOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Simd128_V_Word32_Kind_V_Simd128_V_Word32_Kind_const_147_2c641(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, Simd128ShiftOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_4adc2(operation as *const FixedArityOperationT<2, Simd128ShiftOp>, ExplicitTruncationReducer_14fc_ReduceOperation_41_ddf5_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_43_7e03(this: *mut Self, args: V<Any>, args_2: Simd128SplatOp_Kind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128SplatOp_V_Any_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = Simd128SplatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128SplatOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Any_Kind_V_Any_Kind_const_147_480ac(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, Simd128SplatOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_5101f(operation as *const FixedArityOperationT<1, Simd128SplatOp>, ExplicitTruncationReducer_14fc_ReduceOperation_43_7e03_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_44_1d43(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: V<WordWithBits<128>>,
        args_3: V<WordWithBits<128>>,
        args_4: Simd128TernaryOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128TernaryOp_14a6(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = Simd128TernaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128TernaryOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Simd128_44f5(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, Simd128TernaryOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f47d0(operation as *const FixedArityOperationT<3, Simd128TernaryOp>, ExplicitTruncationReducer_14fc_ReduceOperation_44_1d43_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_42_93ac(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128TestOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128TestOp_V_Simd128_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = Simd128TestOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128TestOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Simd128_Kind_V_Simd128_Kind_const_147_85ad3(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, Simd128TestOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_818f8(operation as *const FixedArityOperationT<1, Simd128TestOp>, ExplicitTruncationReducer_14fc_ReduceOperation_42_93ac_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_39_cd5e(
        this: *mut Self,
        args: V<WordWithBits<128>>,
        args_2: Simd128UnaryOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_Simd128UnaryOp_V_Simd128_Kind(&raw mut (*this).storage_, args, args_2);
        let reps = Simd128UnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<Simd128UnaryOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Simd128_Kind_V_Simd128_Kind_const_147_5dae5(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, Simd128UnaryOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_3e358(operation as *const FixedArityOperationT<1, Simd128UnaryOp>, ExplicitTruncationReducer_14fc_ReduceOperation_39_cd5e_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_90_82c1(
        this: *mut Self,
        args: V<WordWithBits<64>>,
        args_2: StackCheckKind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e086(&raw mut (*this).storage_, args, args_2);
        let reps = StackPointerGreaterThanOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StackPointerGreaterThanOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word64_StackCheckKind_V_Word64_StackCheckKind_const_147_de6dc(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, StackPointerGreaterThanOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_40821(operation as *const FixedArityOperationT<1, StackPointerGreaterThanOp>, ExplicitTruncationReducer_14fc_ReduceOperation_90_82c1_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_91_73ad(this: *mut Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StackSlotOp_i32_i32_bool(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StackSlotOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StackSlotOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_i32_i32_bool_i32_i32_bool_const_147_d576b(args, args_2, args_3);
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, StackSlotOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_9a99e(operation as *const FixedArityOperationT<0, StackSlotOp>, ExplicitTruncationReducer_14fc_ReduceOperation_91_73ad_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_159_6e24(this: *mut Self, args: V<WordWithBits<32>>, args_2: *const i8) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StaticAssertOp_dcd2(&raw mut (*this).storage_, args, args_2);
        let reps = StaticAssertOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StaticAssertOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word32_const_i8_ptr_V_Word32_i8_ptr_const_147_df209(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, StaticAssertOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a4f4a(operation as *const FixedArityOperationT<1, StaticAssertOp>, ExplicitTruncationReducer_14fc_ReduceOperation_159_6e24_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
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
        args_7: __Cr_optional_15d95<u8>,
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
        let inputs = OperationT::<StoreOp>::turboshaft_inputs_034c1(operation as *mut OperationT<StoreOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_ddf6(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11);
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
        args: V<Object>,
        args_2: V<WordWithBits<64>>,
        args_3: V<WordWithBits<64>>,
        args_4: OpIndex,
        args_5: V<WordWithBits<32>>,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_a736(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = StoreDataViewElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StoreDataViewElementOp>::turboshaft_inputs_3d8c7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Object_0cdc(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<5, StoreDataViewElementOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_eff28(operation as *const FixedArityOperationT<5, StoreDataViewElementOp>, ExplicitTruncationReducer_14fc_ReduceOperation_152_f0a7_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_153_51a8(this: *mut Self, args: V<WordWithBits<64>>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StoreMessageOp_V_Word64_V_Object(&raw mut (*this).storage_, args, args_2);
        let reps = StoreMessageOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StoreMessageOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Word64_V_Object_V_Word64_V_Object_const_147_45f40(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, StoreMessageOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_a07d9(operation as *const FixedArityOperationT<2, StoreMessageOp>, ExplicitTruncationReducer_14fc_ReduceOperation_153_51a8_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_154_0094(
        this: *mut Self,
        args: OpIndex,
        args_2: V<Object>,
        args_3: V<WordWithBits<64>>,
        args_4: V<WordWithBits<64>>,
        args_5: OpIndex,
        args_6: ExternalArrayType,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_e653(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = StoreTypedElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StoreTypedElementOp>::turboshaft_inputs_3d8c7(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_OpIndex_V_Object_f84e(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<5, StoreTypedElementOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_df71c(operation as *const FixedArityOperationT<5, StoreTypedElementOp>, ExplicitTruncationReducer_14fc_ReduceOperation_154_0094_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_160_5211(
        this: *mut Self,
        args: V<String_>,
        args_2: V<WordWithBits<64>>,
        args_3: StringAtOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringAtOp_7605(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringAtOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_Word64_Kind_V_String__V_Word64_Kind_const_147_eb3c1(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, StringAtOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_15e7a(operation as *const FixedArityOperationT<2, StringAtOp>, ExplicitTruncationReducer_14fc_ReduceOperation_160_5211_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_161_6080(
        this: *mut Self,
        args: V<String_>,
        args_2: V<String_>,
        args_3: StringComparisonOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_f600(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringComparisonOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringComparisonOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_String__Kind_V_String__V_String__Kind_const_147_5f5b5(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, StringComparisonOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_53d53(operation as *const FixedArityOperationT<2, StringComparisonOp>, ExplicitTruncationReducer_14fc_ReduceOperation_161_6080_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_162_2a7d(
        this: *mut Self,
        args: V<Smi>,
        args_2: V<String_>,
        args_3: V<String_>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringConcatOp_eae4(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringConcatOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringConcatOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_Smi_V_String__V_String__V_Smi_V_String__V_String__const_147_c5192(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, StringConcatOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_7ef44(operation as *const FixedArityOperationT<3, StringConcatOp>, ExplicitTruncationReducer_14fc_ReduceOperation_162_2a7d_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_163_52da(this: *mut Self, args: V<String_>, args_2: V<WordWithBits<64>>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_4593(&raw mut (*this).storage_, args, args_2);
        let reps = StringFromCodePointAtOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringFromCodePointAtOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_Word64_V_String__V_Word64_const_147_e12e6(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, StringFromCodePointAtOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_7d199(operation as *const FixedArityOperationT<2, StringFromCodePointAtOp>, ExplicitTruncationReducer_14fc_ReduceOperation_163_52da_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_164_883b(
        this: *mut Self,
        args: V<String_>,
        args_2: V<String_>,
        args_3: V<Smi>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringIndexOfOp_829a(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringIndexOfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringIndexOfOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_String__V_Smi_V_String__V_String__V_Smi_const_147_0a6a5(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, StringIndexOfOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_e52b5(operation as *const FixedArityOperationT<3, StringIndexOfOp>, ExplicitTruncationReducer_14fc_ReduceOperation_164_883b_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_165_5367(this: *mut Self, args: V<String_>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_StringLengthOp_V_String_(&raw mut (*this).storage_, args);
        let reps = StringLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringLengthOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_String__const_147_3f49b(args);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, StringLengthOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_0df31(operation as *const FixedArityOperationT<1, StringLengthOp>, ExplicitTruncationReducer_14fc_ReduceOperation_165_5367_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_180_751e(
        this: *mut Self,
        args: V<JSFunction>,
        args_2: V<Object>,
        args_3: V<Object>,
        args_4: V_Union_String__Undefined,
        args_5: V<LazyFrameState>,
        args_6: V<Context>,
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation =
            CreateOperation_b25b(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6, args_7);
        let reps = StringLocaleCompareIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringLocaleCompareIntlOp>::turboshaft_inputs_63c8f(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_JSFunction_b63a(args, args_2, args_3, args_4, args_5, args_6, args_7);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<6, StringLocaleCompareIntlOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_f61cb(operation as *const FixedArityOperationT<6, StringLocaleCompareIntlOp>, ExplicitTruncationReducer_14fc_ReduceOperation_180_751e_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_166_9e71(this: *mut Self, args: V<String_>, args_2: V<String_>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_8726(&raw mut (*this).storage_, args, args_2);
        let reps = StringOrOddballStrictEqualOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<StringOrOddballStrictEqualOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_String__V_String__V_String__const_147_bce0f(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, StringOrOddballStrictEqualOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_fae8c(operation as *const FixedArityOperationT<2, StringOrOddballStrictEqualOp>, ExplicitTruncationReducer_14fc_ReduceOperation_166_9e71_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_168_5f45(
        this: *mut Self,
        args: V<String_>,
        args_2: V<WordWithBits<32>>,
        args_3: V<WordWithBits<32>>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_f5ee(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = StringSubstringOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringSubstringOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_String__V_Word32_V_Word32_V_String__V_Word32_V_Word32_const_147_fa35b(
                args, args_2, args_3,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, StringSubstringOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_5643f(operation as *const FixedArityOperationT<3, StringSubstringOp>, ExplicitTruncationReducer_14fc_ReduceOperation_168_5f45_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_181_9795(
        this: *mut Self,
        args: V<String_>,
        args_2: V<LazyFrameState>,
        args_3: V<Context>,
        args_4: StringToCaseIntlOp_Kind,
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_d92b(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = StringToCaseIntlOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<StringToCaseIntlOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_String__ffc8(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, StringToCaseIntlOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_0017a(operation as *const FixedArityOperationT<3, StringToCaseIntlOp>, ExplicitTruncationReducer_14fc_ReduceOperation_181_9795_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_6_450f(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: base_Vector_02473<SwitchOp_Case>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_SwitchOp_cc92(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = SwitchOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<SwitchOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).Reduce_V_Word32_901b(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, SwitchOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_39042(operation as *const FixedArityOperationT<1, SwitchOp>, ExplicitTruncationReducer_14fc_ReduceOperation_6_450f_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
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
        let inputs = OperationT::<TaggedBitcastOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_OpIndex_4abe(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, TaggedBitcastOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_308d6(operation as *const FixedArityOperationT<1, TaggedBitcastOp>, ExplicitTruncationReducer_14fc_ReduceOperation_79_9743_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_2_b03a(
        this: *mut Self,
        args: V<CallTarget>,
        args_2: base_Vector_d161b<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_TailCallOp_918d(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = TailCallOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<TailCallOp>::turboshaft_inputs_c6d90(operation as *mut OperationT<TailCallOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_CallTarget_282c(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        TailCallOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_2_b03a_Lambda { this_: this, _of: std::marker::PhantomData },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_171_fab7(
        this: *mut Self,
        args: V<JSArray>,
        args_2: V<WordWithBits<64>>,
        args_3: V<Any>,
        args_4: TransitionAndStoreArrayElementOp_Kind,
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_39dd(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5, args_6);
        let reps = TransitionAndStoreArrayElementOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<TransitionAndStoreArrayElementOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_JSArray_eb6e(args, args_2, args_3, args_4, args_5, args_6);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, TransitionAndStoreArrayElementOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_691de(operation as *const FixedArityOperationT<3, TransitionAndStoreArrayElementOp>, ExplicitTruncationReducer_14fc_ReduceOperation_171_fab7_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_172_fa01(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: ElementsTransition,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_437e(&raw mut (*this).storage_, args, args_2);
        let reps = TransitionElementsKindOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<TransitionElementsKindOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_HeapObject_ElementsTransition_V_HeapObject_ElementsTransition_const_147_26394(
                args, args_2,
            );
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, TransitionElementsKindOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_6c1a8(operation as *const FixedArityOperationT<1, TransitionElementsKindOp>, ExplicitTruncationReducer_14fc_ReduceOperation_172_fa01_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_173_8995(
        this: *mut Self,
        args: V<HeapObject>,
        args_2: V<Map>,
        args_3: V<EagerFrameState>,
        args_4: ElementsTransitionWithMultipleSources,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_4a6f(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TransitionElementsKindOrCheckMapOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<TransitionElementsKindOrCheckMapOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_HeapObject_270f(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, TransitionElementsKindOrCheckMapOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_23712(operation as *const FixedArityOperationT<3, TransitionElementsKindOrCheckMapOp>, ExplicitTruncationReducer_14fc_ReduceOperation_173_8995_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_94_e03d(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: OptionalV<EagerFrameState>,
        args_3: bool,
        args_4: TrapId,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_TrapIfOp_0d06(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TrapIfOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<TrapIfOp>::turboshaft_inputs_984de(operation as *mut OperationT<TrapIfOp>);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55::<SimplifiedOptimizationReducer_52fc>::new(this as *mut SimplifiedOptimizationReducer_52fc).Reduce_V_Word32_3df0(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        TrapIfOp::Explode_Lambda_IdentityMapper(
            operation,
            ExplicitTruncationReducer_14fc_ReduceOperation_94_e03d_Lambda {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_140_939f(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        args_3: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_ad7c(&raw mut (*this).storage_, args, args_2, args_3);
        let reps = TruncateJSPrimitiveToUntaggedOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs =
            OperationT::<TruncateJSPrimitiveToUntaggedOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_JSPrimitive_8da0(args, args_2, args_3)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, TruncateJSPrimitiveToUntaggedOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_84c54(operation as *const FixedArityOperationT<1, TruncateJSPrimitiveToUntaggedOp>, ExplicitTruncationReducer_14fc_ReduceOperation_140_939f_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_141_927e(
        this: *mut Self,
        args: V<JSPrimitive>,
        args_2: V<EagerFrameState>,
        args_3: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        args_4: FeedbackSource,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_7281(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TruncateJSPrimitiveToWord32OrDeoptOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<TruncateJSPrimitiveToWord32OrDeoptOp>::turboshaft_inputs_d5d49(
            &raw mut (*operation).base.base,
        );
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_JSPrimitive_e6d8(args, args_2, args_3, args_4)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, TruncateJSPrimitiveToWord32OrDeoptOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_9f810(operation as *const FixedArityOperationT<2, TruncateJSPrimitiveToWord32OrDeoptOp>, ExplicitTruncationReducer_14fc_ReduceOperation_141_927e_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_77_6b10(
        this: *mut Self,
        args: V<Float>,
        args_2: TryChangeOp_Kind,
        args_3: FloatRepresentation,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_TryChangeOp_734a(&raw mut (*this).storage_, args, args_2, args_3, args_4);
        let reps = TryChangeOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<TryChangeOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Float_Kind_96f1(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, TryChangeOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_90f45(operation as *const FixedArityOperationT<1, TryChangeOp>, ExplicitTruncationReducer_14fc_ReduceOperation_77_6b10_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_167_2a04(this: *mut Self, args: V<JSTypedArray>, args_2: ElementsKind) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_fe05(&raw mut (*this).storage_, args, args_2);
        let reps = TypedArrayLengthOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<TypedArrayLengthOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_JSTypedArray_ElementsKind_V_JSTypedArray_ElementsKind_const_147_5658d(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, TypedArrayLengthOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_dea54(operation as *const FixedArityOperationT<1, TypedArrayLengthOp>, ExplicitTruncationReducer_14fc_ReduceOperation_167_2a04_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_3_ReduceUnreachableContinuation(this: *mut Self) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_UnreachableOp(&raw mut (*this).storage_);
        let reps = UnreachableOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<UnreachableOp>::turboshaft_inputs_a7de1(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_const_147_d7d42();
        }
        let mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<0, UnreachableOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_33562(operation as *const FixedArityOperationT<0, UnreachableOp>, ExplicitTruncationReducer_14fc_ReduceOperation_3_ReduceUnreachableContinuation_Lambda { this_: this, _of: std::marker::PhantomData }, mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_146_19cd(this: *mut Self, args: V<JSWeakCollection>, args_2: V<Object>) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_7d0d(&raw mut (*this).storage_, args, args_2);
        let reps = WeakCollectionGetOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<WeakCollectionGetOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_V_JSWeakCollection_V_Object_V_JSWeakCollection_V_Object_const_147_f1b5d(args, args_2);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, WeakCollectionGetOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_47d54(operation as *const FixedArityOperationT<2, WeakCollectionGetOp>, ExplicitTruncationReducer_14fc_ReduceOperation_146_19cd_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn ReduceOperation_66_b6a5(
        this: *mut Self,
        args: V<WordWithBits<32>>,
        args_2: V<WordWithBits<32>>,
        args_3: V<WordWithBits<32>>,
        args_4: V<WordWithBits<32>>,
        args_5: Word32PairBinopOp_Kind,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = CreateOperation_4901(&raw mut (*this).storage_, args, args_2, args_3, args_4, args_5);
        let reps = Word32PairBinopOp::inputs_rep(operation, &raw const (*this).inputs_rep_storage_);
        let inputs = OperationT::<Word32PairBinopOp>::turboshaft_inputs_4f1e3(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Word32_74d7(args, args_2, args_3, args_4, args_5);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<4, Word32PairBinopOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_834e3(operation as *const FixedArityOperationT<4, Word32PairBinopOp>, ExplicitTruncationReducer_14fc_ReduceOperation_66_b6a5_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_T_T_Kind_WordRepresentation_27_b45ef<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: V<WordWithBits<N>>,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_T_Kind_WordRepresent_77955::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
            args_4,
        );
        let reps = WordBinopOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<WordBinopOp>::turboshaft_inputs_d5d49(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_T_Kind_WordRepresentation_const_147_3aaf9::<N>(args, args_2, args_3, args_4);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<2, WordBinopOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_f0ce3::<N>(
            operation as *const FixedArityOperationT<2, WordBinopOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65::<
                64,
                turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761<SimplifiedOptimizationReducer_52fc>,
                V<WordWithBits<N>>,
                V<WordWithBits<N>>,
                WordBinopOp_Kind,
                WordRepresentation,
            > {
                this_: this,
                _of: std::marker::PhantomData,
            },
            &raw mut mapper,
        )
    }

    #[inline]
    pub unsafe fn ReduceOperation_123_d578(
        this: *mut Self,
        args: V<Word>,
        args_2: V<Word>,
        args_3: V<EagerFrameState>,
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
        let inputs = OperationT::<WordBinopDeoptOnOverflowOp>::turboshaft_inputs_e0121(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .Reduce_V_Word_V_Word_31d5(args, args_2, args_3, args_4, args_5, args_6, args_7)
            .base;
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<3, WordBinopDeoptOnOverflowOp>::turboshaft_Explode_Lambda_IdentityMapper_Lambda_IdentityMapper_ref_const_1407_8d0e3(operation as *const FixedArityOperationT<3, WordBinopDeoptOnOverflowOp>, ExplicitTruncationReducer_14fc_ReduceOperation_123_d578_Lambda { this_: this, _of: std::marker::PhantomData }, &raw mut mapper)
    }

    #[inline]
    pub unsafe fn turboshaft_ReduceOperation_T_Kind_WordRepresentation_27_6ec3b<const N: usize>(
        this: *mut Self,
        args: V<WordWithBits<N>>,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        // Construct a temporary operation. The operation is needed for generic
        // access to the inputs and the inputs representation.
        let operation = turboshaft_CreateOperation_SmallVector_usize_32_ref_T_Kind_WordRepresentat_dde3f::<N>(
            &raw mut (*this).storage_,
            args,
            args_2,
            args_3,
        );
        let reps = WordUnaryOp::inputs_rep(operation, &raw mut (*this).inputs_rep_storage_);
        let inputs = OperationT::<WordUnaryOp>::turboshaft_inputs_ade39(&raw mut (*operation).base.base);
        let mut has_truncation = false;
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
                    *inputs.op_index(i) =
                        UniformReducerAdapter::<ValueNumberingReducer_ed69>::ReduceChange_OpIndex_Kind_8269(
                            this as *mut UniformReducerAdapter<ValueNumberingReducer_ed69>,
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
            return turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7::<
                SimplifiedOptimizationReducer_52fc,
            >::new(this as *mut SimplifiedOptimizationReducer_52fc)
            .turboshaft_Reduce_T_Kind_WordRepresentation_const_147_686b1::<N>(args, args_2, args_3);
        }
        let mut mapper = rt::room!(Operation_IdentityMapper);
        FixedArityOperationT::<1, WordUnaryOp>::turboshaft_Explode_Lambda_IdentityMapper_ref_const_1407_b5c25::<N>(
            operation as *const FixedArityOperationT<1, WordUnaryOp>,
            turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5::<
                71,
                turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7<SimplifiedOptimizationReducer_52fc>,
                V<WordWithBits<N>>,
                WordUnaryOp_Kind,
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
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_72_7c24_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        72,
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<32>>,
        OverflowCheckedUnaryOp_Kind,
        WordRepresentation,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_148_8f49_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        148,
        turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d<SimplifiedOptimizationReducer_52fc>,
        V<Object>,
        V<WordWithBits<32>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_127_c6df_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        127,
        turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13<SimplifiedOptimizationReducer_52fc>,
        V<HeapObject>,
        OptionalV<Map>,
        ZoneCompactSet<MapRef>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_73_afeb_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        73,
        turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<32>>,
        FloatUnaryOp_Kind,
        FloatRepresentation,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_102_31cc_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        102,
        turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3<SimplifiedOptimizationReducer_52fc>,
        V<CallTarget>,
        OptionalV<LazyFrameState>,
        base_Vector_d161b<OpIndex>,
        *const TSCallDescriptor,
        OpEffects,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_7_1be4_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        7,
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491<SimplifiedOptimizationReducer_52fc>,
        V<EagerFrameState>,
        *const DeoptimizeParameters,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_121_52b5_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        121,
        turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29<SimplifiedOptimizationReducer_52fc>,
        V<BigInt>,
        BigIntUnaryOp_Kind,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_9e795<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
    Ts5,
    Ts6,
> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_123_d578_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_9e795<
        123,
        turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Word>,
        V<Word>,
        V<EagerFrameState>,
        WordBinopDeoptOnOverflowOp_Kind,
        WordRepresentation,
        FeedbackSource,
        CheckForMinusZeroMode,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
    Ts5,
> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_80_e8ec_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        80,
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<FloatWithBits<32>>,
        V<FloatWithBits<32>>,
        RegisterRepresentation,
        BranchHint,
        SelectOp_Implementation,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_75_20e4_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        75,
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<64>>,
        V<FloatWithBits<64>>,
        ComparisonOp_Kind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_18_9dd6_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        18,
        turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7<SimplifiedOptimizationReducer_52fc>,
        V<FixedArray>,
        ModuleTypeIndex,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_71_0bc5_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        71,
        turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        WordUnaryOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_3d74_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<32>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        FloatRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_187_850f_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        187,
        turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<32>>,
        ExternalPointerTag,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_db1b_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<32>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        FloatRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_80_a4e2_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        80,
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<Any>,
        V<Any>,
        RegisterRepresentation,
        BranchHint,
        SelectOp_Implementation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_70_bf11_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        70,
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        OverflowCheckedBinopOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_130_d390_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        130,
        turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        NumericKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_81_1f86_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        81,
        turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251<SimplifiedOptimizationReducer_52fc>,
        OpIndex,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_2f82_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        WordRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_106_8ae0_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        106,
        turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27<SimplifiedOptimizationReducer_52fc>,
        V<Any>,
        u16,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_43_7e03_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        43,
        turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb<SimplifiedOptimizationReducer_52fc>,
        V<Any>,
        Simd128SplatOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_75_1735_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        75,
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        ComparisonOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_1_6639_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        1,
        turboshaft_UniformReducerAdapter_ReduceGotoContinuation_8c871<SimplifiedOptimizationReducer_52fc>,
        *mut Block,
        bool,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_147_cfbe_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        147,
        turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        V<WordWithBits<32>>,
        ExternalArrayType,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_74_305a_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        74,
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627<SimplifiedOptimizationReducer_52fc>,
        V<Word>,
        V<WordWithBits<32>>,
        ShiftOp_Kind,
        WordRepresentation,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<const OPCODE: u8, Continuation, Ts0> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_92_c2bb_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        92,
        turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab<SimplifiedOptimizationReducer_52fc>,
        FrameConstantOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_105_da76_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        105,
        turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427<SimplifiedOptimizationReducer_52fc>,
        base_Vector_d161b<V<Any>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_129_0284_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        129,
        turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7<SimplifiedOptimizationReducer_52fc>,
        V<Object>,
        ObjectIsOp_Kind,
        ObjectIsOp_InputAssumptions,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_82_efd1_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        ExternalReference,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_157_3e54_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        157,
        turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        NewArrayOp_Kind,
        AllocationType,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_2_b03a_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        2,
        turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d<SimplifiedOptimizationReducer_52fc>,
        V<CallTarget>,
        base_Vector_d161b<OpIndex>,
        *const TSCallDescriptor,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_94_e03d_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        94,
        turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        OptionalV<EagerFrameState>,
        bool,
        TrapId,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_101_f446_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        101,
        turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5<SimplifiedOptimizationReducer_52fc>,
        base_Vector_d161b<OpIndex>,
        bool,
        *const FrameStateData,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_138_a909_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        138,
        turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9<
            SimplifiedOptimizationReducer_52fc,
        >,
        V_Untagged,
        ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
        RegisterRepresentation,
        ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
        CheckForMinusZeroMode,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<const OPCODE: u8, Continuation> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<Continuation>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_3_ReduceUnreachableContinuation_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<
        3,
        turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79<SimplifiedOptimizationReducer_52fc>,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_86_85ce_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_139_19de_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        139,
        turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Word>,
        V<EagerFrameState>,
        RegisterRepresentation,
        ConvertWordToSmiOrDeoptOp_InputInterpretation,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_162_2a7d_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        162,
        turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f<SimplifiedOptimizationReducer_52fc>,
        V<Smi>,
        V<String_>,
        V<String_>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_137_8041_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        137,
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        V<EagerFrameState>,
        ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_117_7247_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        117,
        turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_158_27de_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        158,
        turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185<SimplifiedOptimizationReducer_52fc>,
        AbortReason,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_150_1f64_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        150,
        turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343<SimplifiedOptimizationReducer_52fc>,
        V<Object>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_100_fd17_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        100,
        turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059<SimplifiedOptimizationReducer_52fc>,
        base_Vector_d161b<OpIndex>,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_163_52da_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        163,
        turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<String_>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_89_8e27_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        89,
        turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33<SimplifiedOptimizationReducer_52fc>,
        i32,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_186_71e6_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        186,
        turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9<SimplifiedOptimizationReducer_52fc>,
        V<Context>,
        OptionalV<LazyFrameState>,
        JSStackCheckOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_78_09fb_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        78,
        turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_134_e5b6_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        134,
        turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593<SimplifiedOptimizationReducer_52fc>,
        V<Object>,
        ConvertOp_Kind,
        ConvertOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_75_6e30_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        75,
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
        OpIndex,
        OpIndex,
        ComparisonOp_Kind,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_153_51a8_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        153,
        turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        V<Object>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_80_2c29_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        80,
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        RegisterRepresentation,
        BranchHint,
        SelectOp_Implementation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_87_d073_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        87,
        turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573<SimplifiedOptimizationReducer_52fc>,
        V<Object>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_168_5f45_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        168,
        turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99<SimplifiedOptimizationReducer_52fc>,
        V<String_>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_65_db70_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        65,
        turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<32>>,
        V<FloatWithBits<32>>,
        FloatBinopOp_Kind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_114_3316_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        114,
        turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf<SimplifiedOptimizationReducer_52fc>,
        V<String_>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_70_7827_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        70,
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        OverflowCheckedBinopOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_38_3905_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        38,
        turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<128>>,
        V<WordWithBits<128>>,
        Simd128BinopOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_181_9795_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        181,
        turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d<SimplifiedOptimizationReducer_52fc>,
        V<String_>,
        V<LazyFrameState>,
        V<Context>,
        StringToCaseIntlOp_Kind,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_82_c18d_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        ConstantOp_Storage,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_103_dac3_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<
        103,
        turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033<SimplifiedOptimizationReducer_52fc>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_82_f699_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        Tagged_Smi,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_6994_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        WordRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_124_a671_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        124,
        turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        V<Object>,
        V<EagerFrameState>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_95_b155_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<
        95,
        turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57<SimplifiedOptimizationReducer_52fc>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_165_5367_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        165,
        turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9<SimplifiedOptimizationReducer_52fc>,
        V<String_>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_80_3c6e_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        80,
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        RegisterRepresentation,
        BranchHint,
        SelectOp_Implementation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_41_ddf5_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        41,
        turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<128>>,
        V<WordWithBits<32>>,
        Simd128ShiftOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_39_cd5e_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        39,
        turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<128>>,
        Simd128UnaryOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_172_fa01_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        172,
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<HeapObject>,
        ElementsTransition,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_154_0094_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        154,
        turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735<SimplifiedOptimizationReducer_52fc>,
        OpIndex,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        OpIndex,
        ExternalArrayType,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_107_ReduceDebugBreakContinuation_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<
        107,
        turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf<SimplifiedOptimizationReducer_52fc>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_173_8995_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        173,
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<HeapObject>,
        V<Map>,
        V<EagerFrameState>,
        ElementsTransitionWithMultipleSources,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a96f1<
    const OPCODE: u8,
    Continuation,
    Ts0,
    Ts1,
    Ts2,
    Ts3,
    Ts4,
    Ts5,
    Ts6,
    Ts7,
    Ts8,
> {
    pub this_: *mut ExplicitTruncationReducer_14fc,
    pub _of: std::marker::PhantomData<(Continuation, Ts0, Ts1, Ts2, Ts3, Ts4, Ts5, Ts6, Ts7, Ts8)>,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_183_22ac_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a96f1<
        183,
        turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<JSReceiver>,
        V<Object>,
        V<Context>,
        V<LazyFrameState>,
        usize,
        NameRef,
        FeedbackSource,
        bool,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_142_4bce_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        142,
        turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479<SimplifiedOptimizationReducer_52fc>,
        V<JSArray>,
        DoubleArrayMinMaxOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_75_62e4_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        75,
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        ComparisonOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_145_2806_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        145,
        turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        OpIndex,
        FindOrderedHashEntryOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_156_48f0_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        156,
        turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Smi>,
        CreateArgumentsType,
        i32,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_82_1a8d_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        Handle<HeapObject>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_185_bd9b_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<
        185,
        turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff<
            SimplifiedOptimizationReducer_52fc,
        >,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_159_6e24_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        159,
        turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        *const i8,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_b4b2_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<64>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        FloatRepresentation,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_166_9e71_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        166,
        turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<String_>,
        V<String_>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_146_19cd_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        146,
        turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f<SimplifiedOptimizationReducer_52fc>,
        V<JSWeakCollection>,
        V<Object>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_90_82c1_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        90,
        turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<64>>,
        StackCheckKind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_140_939f_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        140,
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<JSPrimitive>,
        TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
        TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_128_330d_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        128,
        turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b<SimplifiedOptimizationReducer_52fc>,
        V<Float>,
        NumericKind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_180_751e_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_9e795<
        180,
        turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<JSFunction>,
        V<Object>,
        V<Object>,
        V_Union_String__Undefined,
        V<LazyFrameState>,
        V<Context>,
        StrongAlias<LazyDeoptOnThrowTag, bool>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_143_7fed_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        143,
        turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        V<Object>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_152_f0a7_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        152,
        turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        OpIndex,
        V<WordWithBits<32>>,
        ExternalArrayType,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_135_d366_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        135,
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<JSPrimitive>,
        V<Context>,
        V<JSGlobalProxy>,
        ConvertReceiverMode,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_132_066b_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        132,
        turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5<SimplifiedOptimizationReducer_52fc>,
        V<Object>,
        V<Object>,
        SameValueOp_Mode,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_77_6b10_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        77,
        turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b<SimplifiedOptimizationReducer_52fc>,
        V<Float>,
        TryChangeOp_Kind,
        FloatRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_96_5081_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        96,
        turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_167_2a04_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        167,
        turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61<SimplifiedOptimizationReducer_52fc>,
        V<JSTypedArray>,
        ElementsKind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_175_7f0c_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        175,
        turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b<
            SimplifiedOptimizationReducer_52fc,
        >,
        OpIndex,
        RegisterRepresentation,
        Type,
        bool,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_120_053d_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        120,
        turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f<SimplifiedOptimizationReducer_52fc>,
        V<BigInt>,
        V<BigInt>,
        BigIntComparisonOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_126_d9ee_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        126,
        turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3<SimplifiedOptimizationReducer_52fc>,
        V<HeapObject>,
        V<EagerFrameState>,
        OptionalV<Map>,
        ZoneCompactSet<MapRef>,
        Flags<u8>,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_136_1771_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        136,
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<JSPrimitive>,
        ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
        ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_3e2a_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<64>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        FloatRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_79_9743_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        79,
        turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561<SimplifiedOptimizationReducer_52fc>,
        OpIndex,
        RegisterRepresentation,
        RegisterRepresentation,
        TaggedBitcastOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_45_4112_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        45,
        turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<128>>,
        Simd128ExtractLaneOp_Kind,
        u8,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_93_a8c3_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        93,
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<EagerFrameState>,
        bool,
        *const DeoptimizeParameters,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_74_479a_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        74,
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        ShiftOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_177_363a_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        177,
        turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301<SimplifiedOptimizationReducer_52fc>,
        V<EagerFrameState>,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_83_ff42_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<
        83,
        turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd<SimplifiedOptimizationReducer_52fc>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_74_cdea_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        74,
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        V<WordWithBits<32>>,
        ShiftOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_119_79a1_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        119,
        turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5<SimplifiedOptimizationReducer_52fc>,
        V<BigInt>,
        V<BigInt>,
        V<EagerFrameState>,
        BigIntBinopOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_149_d44c_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        149,
        turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_112_2813_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        112,
        turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f<SimplifiedOptimizationReducer_52fc>,
        *const i8,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_171_fab7_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        171,
        turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<JSArray>,
        V<WordWithBits<64>>,
        V<Any>,
        TransitionAndStoreArrayElementOp_Kind,
        MaybeHandle<Map>,
        MaybeHandle<Map>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_85_3697_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        85,
        turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b<SimplifiedOptimizationReducer_52fc>,
        V<HeapObject>,
        V<WordWithBits<64>>,
        LoadOp_Kind,
        TagRange,
        i32,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_75_7c8c_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        75,
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<32>>,
        V<FloatWithBits<32>>,
        ComparisonOp_Kind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_118_d63e_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        118,
        turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95<SimplifiedOptimizationReducer_52fc>,
        ArgumentsLengthOp_Kind,
        i32,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_161_6080_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        161,
        turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39<SimplifiedOptimizationReducer_52fc>,
        V<String_>,
        V<String_>,
        StringComparisonOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_144_1a38_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        144,
        turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79<SimplifiedOptimizationReducer_52fc>,
        V<LazyFrameState>,
        V<Object>,
        V<Context>,
        base_Vector_d161b<OpIndex>,
        *const FastApiCallParameters,
        base_Vector_d161b<RegisterRepresentation>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_4_8dd2_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        4,
        turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        base_Vector_d161b<OpIndex>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_74f6_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        WordRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_88_68dd_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        88,
        turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809<SimplifiedOptimizationReducer_52fc>,
        i32,
        RegisterRepresentation,
        *const i8,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_82_c6d0_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        Float64,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_151_436e_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        151,
        turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01<SimplifiedOptimizationReducer_52fc>,
        OpIndex,
        V<Object>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        ExternalArrayType,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExplicitTruncationReducer_14fc_ReduceOperation_110_a677_Lambda {
    pub this_: *mut ExplicitTruncationReducer_14fc,
}

pub type ExplicitTruncationReducer_14fc_ReduceOperation_111_143f_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_cfdab<
        111,
        turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7<SimplifiedOptimizationReducer_52fc>,
        AtomicMemoryOrder,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_170_5236_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        170,
        turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<String_>,
        V<String_>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_80_c3d5_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        80,
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<Undefined>,
        V<Object>,
        RegisterRepresentation,
        BranchHint,
        SelectOp_Implementation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_5_e5cc_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        5,
        turboshaft_UniformReducerAdapter_ReduceBranchContinuation_e02ab<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        *mut Block,
        *mut Block,
        BranchHint,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_72_0cc8_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        72,
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<64>>,
        OverflowCheckedUnaryOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_64_62b4_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        64,
        turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        V<WordWithBits<64>>,
        WordBinopOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_84_6cc6_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_9e795<
        84,
        turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf<SimplifiedOptimizationReducer_52fc>,
        OpIndex,
        OptionalOpIndex,
        LoadOp_Kind,
        MemoryRepresentation,
        RegisterRepresentation,
        i32,
        u8,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_66_b6a5_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        66,
        turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        Word32PairBinopOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_184_fdf3_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        184,
        turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<64>>,
        AllocationType,
        AllocationAlignment,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_44_1d43_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        44,
        turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<128>>,
        V<WordWithBits<128>>,
        V<WordWithBits<128>>,
        Simd128TernaryOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_6_450f_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        6,
        turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        base_Vector_02473<SwitchOp_Case>,
        *mut Block,
        BranchHint,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_116_0c5c_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_3fcc5<
        116,
        turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f<
            SimplifiedOptimizationReducer_52fc,
        >,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_82_6dfc_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        usize,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_160_5211_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        160,
        turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d<SimplifiedOptimizationReducer_52fc>,
        V<String_>,
        V<WordWithBits<64>>,
        StringAtOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_133_51e1_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        133,
        turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27<SimplifiedOptimizationReducer_52fc>,
        V_Untagged,
        V<EagerFrameState>,
        ChangeOrDeoptOp_Kind,
        CheckForMinusZeroMode,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_91_73ad_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        91,
        turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419<SimplifiedOptimizationReducer_52fc>,
        i32,
        i32,
        bool,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_46_b532_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        46,
        turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<128>>,
        V<Any>,
        Simd128ReplaceLaneOp_Kind,
        u8,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_65_22c5_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        65,
        turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<64>>,
        V<FloatWithBits<64>>,
        FloatBinopOp_Kind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_164_883b_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        164,
        turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5<SimplifiedOptimizationReducer_52fc>,
        V<String_>,
        V<String_>,
        V<Smi>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_155_3738_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_9e795<
        155,
        turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<Object>,
        V<Object>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        V<EagerFrameState>,
        GrowFastElementsMode,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_125_62ae_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_9e795<
        125,
        turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3<SimplifiedOptimizationReducer_52fc>,
        V<HeapObject>,
        V<EagerFrameState>,
        NameRef,
        WeakHomomorphicFixedArrayRef,
        i32,
        bool,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_109_07db_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a96f1<
        109,
        turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db<SimplifiedOptimizationReducer_52fc>,
        V<Any>,
        V<WordWithBits<64>>,
        OpIndex,
        OpIndex,
        AtomicRMWOp_BinOp,
        RegisterRepresentation,
        MemoryRepresentation,
        MemoryAccessKind,
        RegisterRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_122_bf39_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        122,
        turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd<SimplifiedOptimizationReducer_52fc>,
        V<Object>,
        V<EagerFrameState>,
        Handle<FeedbackCell>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_131_4d06_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        131,
        turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<64>>,
        V<FloatWithBits<64>>,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_141_927e_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        141,
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<JSPrimitive>,
        V<EagerFrameState>,
        ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
        FeedbackSource,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_71_4359_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        71,
        turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        WordUnaryOp_Kind,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_42_93ac_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        42,
        turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<128>>,
        Simd128TestOp_Kind,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_76_da5f_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        WordRepresentation,
        WordRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_82_e37d_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        Float32,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_73_f532_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        73,
        turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<64>>,
        FloatUnaryOp_Kind,
        FloatRepresentation,
    >;

pub type ExplicitTruncationReducer_14fc_ReduceOperation_64_5bb9_Lambda =
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        64,
        turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<WordWithBits<32>>,
        WordBinopOp_Kind,
        WordRepresentation,
    >;

impl ExplicitTruncationReducer_14fc_ReduceOperation_3_ReduceUnreachableContinuation_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_const_63_14bb0(this: *const Self) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceUnreachableContinuation_8fa79::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_const_147_d7d42()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_103_dac3_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_const_63_57676(this: *const Self) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceCatchBlockBeginContinuation_7b033::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_const_147_a4c01().base
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_95_b155_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_const_63_839a0(this: *const Self) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadStackPointerContinuation_c4b57::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_const_147_323c5()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_107_ReduceDebugBreakContinuation_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_const_63_495a1(this: *const Self) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceDebugBreakContinuation_02baf::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_const_147_8b1f3()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_185_bd9b_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_const_63_0af85(this: *const Self) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceMajorGCForCompilerTestingContinuation_51aff::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_const_147_6534c()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_83_ff42_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_const_63_76a0c(this: *const Self) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadRootRegisterContinuation_04fcd::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_const_147_8d07d()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_116_0c5c_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_const_63_39939(this: *const Self) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceGetContinuationPreservedEmbedderDataContinuation_c794f::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_const_147_0fb32()
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_112_2813_Lambda {
    #[inline]
    pub unsafe fn call_const_i8_ptr(this: *const Self, args: *const i8) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceCommentContinuation_a6e3f::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_const_i8_ptr_i8_ptr_const_147_4c3cd(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_89_8e27_Lambda {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, args: i32) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceOsrValueContinuation_eca33::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_i32_i32_const_147_0c271(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_91_73ad_Lambda {
    #[inline]
    pub unsafe fn call_i32_i32_bool(this: *const Self, args: i32, args_2: i32, args_3: bool) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStackSlotContinuation_4f419::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_i32_i32_bool_i32_i32_bool_const_147_d576b(args, args_2, args_3)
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
        turboshaft_UniformReducerAdapter_ReduceParameterContinuation_83809::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_i32_034e(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_101_f446_Lambda {
    #[inline]
    pub unsafe fn call_Vector_OpIndex_31d4(
        this: *const Self,
        args: base_Vector_02473<OpIndex>,
        args_2: bool,
        args_3: *const FrameStateData,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceFrameStateContinuation_414e5::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Vector_OpIndex_d787(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_100_fd17_Lambda {
    #[inline]
    pub unsafe fn call_Vector_OpIndex_d96a(
        this: *const Self,
        args: base_Vector_02473<OpIndex>,
        args_2: RegisterRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReducePhiContinuation_62059::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_Vector_OpIndex_3c4c(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_105_da76_Lambda {
    #[inline]
    pub unsafe fn call_Vector_OpIndex(this: *const Self, args: base_Vector_02473<OpIndex>) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceMakeTupleContinuation_29427::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_Vector_OpIndex_Vector_OpIndex_const_147_c8d3b(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_158_27de_Lambda {
    #[inline]
    pub unsafe fn call_AbortReason(this: *const Self, args: AbortReason) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceRuntimeAbortContinuation_7c185::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_AbortReason_AbortReason_const_147_51c2c(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_111_143f_Lambda {
    #[inline]
    pub unsafe fn call_AtomicMemoryOrder(this: *const Self, args: AtomicMemoryOrder) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceMemoryBarrierContinuation_585a7::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_AtomicMemoryOrder_AtomicMemoryOrder_const_147_5ad08(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_118_d63e_Lambda {
    #[inline]
    pub unsafe fn call_Kind_i32(this: *const Self, args: ArgumentsLengthOp_Kind, args_2: i32) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceArgumentsLengthContinuation_a2d95::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_Kind_i32_Kind_i32_const_147_4df5d(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_1_6639_Lambda {
    #[inline]
    pub unsafe fn call_Block_ptr_bool(this: *const Self, args: *mut Block, args_2: bool) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceGotoContinuation_8c871::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_Block_ptr_bool_Block_ptr_bool_const_147_dc042(args, args_2)
        .base
    }
}

impl<Ts1: Copy>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a2561<
        82,
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3<SimplifiedOptimizationReducer_52fc>,
        ConstantOp_Kind,
        Ts1,
    >
{
    #[inline]
    pub unsafe fn call(this: *const Self, args: ConstantOp_Kind, args_2: ConstantOp_Storage) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceConstantContinuation_9d3e3::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_Kind_Storage_Kind_Storage_const_147_6b55e(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_92_c2bb_Lambda {
    #[inline]
    pub unsafe fn call_Kind(this: *const Self, args: FrameConstantOp_Kind) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceFrameConstantContinuation_888ab::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_Kind_Kind_const_147_c524c(args)
    }
}

impl<Ts0: Copy, Ts3: Copy>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        75,
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647<SimplifiedOptimizationReducer_52fc>,
        Ts0,
        Ts0,
        ComparisonOp_Kind,
        Ts3,
    >
{
    #[inline]
    pub unsafe fn call_RegisterRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ComparisonOp_Kind,
        args_4: RegisterRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceComparisonContinuation_dc647::<SimplifiedOptimizationReducer_52fc>::new(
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
        turboshaft_UniformReducerAdapter_ReduceLoadContinuation_d54cf::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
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
        args_7: __Cr_optional_15d95<u8>,
        args_8: i32,
        args_9: u8,
        args_10: bool,
        args_11: TrustedPointerTag,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStoreContinuation_a11f9::<SimplifiedOptimizationReducer_52fc>::new(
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
        turboshaft_UniformReducerAdapter_ReducePendingLoopPhiContinuation_7c251::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_RegisterRepresentation_OpIndex_RegisterRepresentation_const_147_743a5(args, args_2)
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
        turboshaft_UniformReducerAdapter_ReduceTaggedBitcastContinuation_d3561::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_4abe(args, args_2, args_3, args_4)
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
        turboshaft_UniformReducerAdapter_ReduceCheckTurboshaftTypeOfContinuation_8f82b::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceLoadTypedElementContinuation_67f01::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_5e46(args, args_2, args_3, args_4, args_5)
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
        turboshaft_UniformReducerAdapter_ReduceStoreTypedElementContinuation_6e735::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_9745(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_121_52b5_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_Kind_OpIndex_Kind_const_63_82206(
        this: *const Self,
        args: OpIndex,
        args_2: BigIntUnaryOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceBigIntUnaryContinuation_e4d29::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Kind_OpIndex_Kind_const_147_12e4a(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_120_053d_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_63_32f01(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: BigIntComparisonOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceBigIntComparisonContinuation_d095f::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_147_3b062(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_119_79a1_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_const_63_4fc98(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: BigIntBinopOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceBigIntBinopContinuation_3c4c5::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_const_147_a3849(
            args, args_2, args_3, args_4,
        )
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
        turboshaft_UniformReducerAdapter_ReduceJSStackCheckContinuation_350b9::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OptionalOpIndex_Kind_OpIndex_OptionalOpIndex_Kind_const_147_9d4c3(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_18_9dd6_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ModuleTypeIndex(this: *const Self, args: OpIndex, args_2: ModuleTypeIndex) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceRttCanonContinuation_487b7::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_ModuleTypeIndex_OpIndex_ModuleTypeIndex_const_147_e916d(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_172_fa01_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ElementsTransition(
        this: *const Self,
        args: OpIndex,
        args_2: ElementsTransition,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindContinuation_53d65::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_ElementsTransition_OpIndex_ElementsTransition_const_147_35f10(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_127_c6df_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_1f8b(
        this: *const Self,
        args: OpIndex,
        args_2: OptionalOpIndex,
        args_3: ZoneCompactSet<MapRef>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceCompareMapsContinuation_43f13::<SimplifiedOptimizationReducer_52fc>::new(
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
        turboshaft_UniformReducerAdapter_ReduceTransitionElementsKindOrCheckMapContinuation_996cb::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceCheckHomomorphicContinuation_b3ac3::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_f63d(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_126_d9ee_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_4647(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OptionalOpIndex,
        args_4: ZoneCompactSet<MapRef>,
        args_5: Flags<u8>,
        args_6: FeedbackSource,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceCheckMapsContinuation_0f7f3::<SimplifiedOptimizationReducer_52fc>::new(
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
        args_4: TagRange,
        args_5: i32,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadTrustedPointerContinuation_8ef8b::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_eb3a(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_142_4bce_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_Kind_OpIndex_Kind_const_63_562ce(
        this: *const Self,
        args: OpIndex,
        args_2: DoubleArrayMinMaxOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceDoubleArrayMinMaxContinuation_a6479::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_Kind_OpIndex_Kind_const_147_3a3cd(args, args_2)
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
        args_5: MaybeHandle<Map>,
        args_6: MaybeHandle<Map>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceTransitionAndStoreArrayElementContinuation_3a4bf::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        args_7: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringLocaleCompareIntlContinuation_fb631::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        args_9: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadDictionaryFieldContinuation_c8f35::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_4286(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_167_2a04_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ElementsKind(this: *const Self, args: OpIndex, args_2: ElementsKind) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceTypedArrayLengthContinuation_e8d61::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_ElementsKind_OpIndex_ElementsKind_const_147_3b5bf(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_146_19cd_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_7945b(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceWeakCollectionGetContinuation_d5e5f::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_6ff11(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_117_7247_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_const_63_94dc2(this: *const Self, args: OpIndex) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSetContinuationPreservedEmbedderDataContinuation_8077b::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_OpIndex_const_147_6c4f5(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_87_d073_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_const_63_e5f09(this: *const Self, args: OpIndex) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceRetainContinuation_fb573::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_OpIndex_const_147_dd15d(args)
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
        turboshaft_UniformReducerAdapter_ReduceConvertContinuation_09593::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Kind_Kind_OpIndex_Kind_Kind_const_147_c9855(args, args_2, args_3)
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
        turboshaft_UniformReducerAdapter_ReduceObjectIsNumericValueContinuation_6548d::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceObjectIsContinuation_6a3d7::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Kind_InputAssumptions_OpIndex_Kind_InputAssumptions_const_147_e0ec2(
            args, args_2, args_3,
        )
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_145_2806_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_63_e282a(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FindOrderedHashEntryOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceFindOrderedHashEntryContinuation_41517::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_147_073ff(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_143_7fed_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_e1723(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceEnsureWritableFastElementsContinuation_8f37f::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_40be9(args, args_2)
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
        turboshaft_UniformReducerAdapter_ReduceSameValueContinuation_338c5::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_OpIndex_Mode_OpIndex_OpIndex_Mode_const_147_d7a32(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_124_a671_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_63_361e9(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceCheckEqualsInternalizedStringContinuation_f741f::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_147_0ad9d(args, args_2, args_3)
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
        turboshaft_UniformReducerAdapter_ReduceMaybeGrowFastElementsContinuation_57bbf::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .Reduce_OpIndex_OpIndex_884e(args, args_2, args_3, args_4, args_5, args_6, args_7)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_122_bf39_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_OpIndex_d362(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Handle<FeedbackCell>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceCheckedClosureContinuation_7bdfd::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_859e(args, args_2, args_3)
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
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedOrDeoptContinuation_a7b35::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .Reduce_OpIndex_OpIndex_19f1(args, args_2, args_3, args_4, args_5, args_6)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_148_8f49_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_83c3a(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadFieldByIndexContinuation_30e5d::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_281f6(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_150_1f64_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_967c6(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadStackArgumentContinuation_60343::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_562f5(args, args_2)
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
        turboshaft_UniformReducerAdapter_ReduceStoreDataViewElementContinuation_6acb3::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceLoadDataViewElementContinuation_d9b03::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_02ea(args, args_2, args_3, args_4, args_5)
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
        turboshaft_UniformReducerAdapter_ReduceNewArgumentsElementsContinuation_a4dd3::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_CreateArgumentsType_i32_OpIndex_CreateArgumentsType_i32_const_147_e442e(
            args, args_2, args_3,
        )
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_162_2a7d_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_63_aba48(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringConcatContinuation_0045f::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_147_94c8d(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_114_3316_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_const_63_48b9e(this: *const Self, args: OpIndex) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceAbortCSADcheckContinuation_f6ccf::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_const_147_b3b45(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_165_5367_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_const_63_c3dd3(this: *const Self, args: OpIndex) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringLengthContinuation_18ba9::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_const_147_60670(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_166_9e71_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_f7073(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringOrOddballStrictEqualContinuation_b9347::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_79493(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_161_6080_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_63_29446(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringComparisonOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringComparisonContinuation_1de39::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_147_ebbd4(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_164_883b_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_63_d6870(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringIndexOfContinuation_51ec5::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_147_742e1(args, args_2, args_3)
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
        args_5: StrongAlias<LazyDeoptOnThrowTag, bool>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringToCaseIntlContinuation_bdb6d::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_020e(args, args_2, args_3, args_4, args_5)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_168_5f45_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_63_e81a1(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringSubstringContinuation_9ea99::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_147_24281(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_163_52da_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_5ba6a(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringFromCodePointAtContinuation_a3261::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_14308(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_160_5211_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_63_13a68(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: StringAtOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStringAtContinuation_df29d::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_147_a8f8f(args, args_2, args_3)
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
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToUntaggedContinuation_581e9::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToUntaggedContinuation_1d223::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceConvertJSPrimitiveToObjectContinuation_3fca1::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceTruncateJSPrimitiveToWord32OrDeoptContinuation_54647::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceProjectionContinuation_ffa27::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_u16_20a4(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_43_7e03_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_Kind_OpIndex_Kind_const_63_1ec0f(
        this: *const Self,
        args: OpIndex,
        args_2: Simd128SplatOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSimd128SplatContinuation_178eb::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_Kind_OpIndex_Kind_const_147_03283(args, args_2)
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
        turboshaft_UniformReducerAdapter_ReduceAtomicRMWContinuation_032db::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_aec8(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_7_1be4_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_56fc(this: *const Self, args: OpIndex, args_2: *const DeoptimizeParameters) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeContinuation_54491::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_0c8d(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_177_363a_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_FeedbackSource(this: *const Self, args: OpIndex, args_2: FeedbackSource) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReducePrepareForLoopContinuation_fa301::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_FeedbackSource_OpIndex_FeedbackSource_const_147_c9959(args, args_2)
    }
}

impl<T: Copy, Ts3: Copy, Ts4: Copy>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_5cf5b<
        76,
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35<SimplifiedOptimizationReducer_52fc>,
        V<T>,
        ChangeOp_Kind,
        ChangeOp_Assumption,
        Ts3,
        Ts4,
    >
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        args: OpIndex,
        args_2: ChangeOp_Kind,
        args_3: ChangeOp_Assumption,
        args_4: RegisterRepresentation,
        args_5: RegisterRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceChangeContinuation_8aa35::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_Kind_83ee(args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        73,
        turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<N>>,
        FloatUnaryOp_Kind,
        FloatRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_FloatRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: FloatUnaryOp_Kind,
        args_3: FloatRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceFloatUnaryContinuation_c28c5::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Kind_FloatRepresentation_OpIndex_Kind_FloatRepresentation_const_147_d11fe(
            args, args_2, args_3,
        )
    }
}

impl<const N: usize>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        65,
        turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41<SimplifiedOptimizationReducer_52fc>,
        V<FloatWithBits<N>>,
        V<FloatWithBits<N>>,
        FloatBinopOp_Kind,
        FloatRepresentation,
    >
{
    #[inline]
    pub unsafe fn call_FloatRepresentation(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: FloatBinopOp_Kind,
        args_4: FloatRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceFloatBinopContinuation_d6a41::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_6e7b(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_131_4d06_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_1e09c(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceFloat64SameValueContinuation_ba8cd::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_63549(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_144_1a38_Lambda {
    #[inline]
    pub unsafe fn call_V_LazyFrameState_efc8(
        this: *const Self,
        args: V<LazyFrameState>,
        args_2: OpIndex,
        args_3: V<Context>,
        args_4: base_Vector_02473<OpIndex>,
        args_5: *const FastApiCallParameters,
        args_6: base_Vector_d161b<RegisterRepresentation>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceFastApiCallContinuation_91e79::<SimplifiedOptimizationReducer_52fc>::new(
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
        turboshaft_UniformReducerAdapter_ReduceFloatIsContinuation_0ef5b::<SimplifiedOptimizationReducer_52fc>::new(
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
        turboshaft_UniformReducerAdapter_ReduceTryChangeContinuation_a746b::<SimplifiedOptimizationReducer_52fc>::new(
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
        turboshaft_UniformReducerAdapter_ReduceConvertUntaggedToJSPrimitiveContinuation_462f9::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceChangeOrDeoptContinuation_f8a27::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_4e13(args, args_2, args_3, args_4, args_5).base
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
        turboshaft_UniformReducerAdapter_ReduceConvertWordToSmiOrDeoptContinuation_63aa7::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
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
        turboshaft_UniformReducerAdapter_ReduceWordBinopDeoptOnOverflowContinuation_9ab05::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .Reduce_OpIndex_OpIndex_7eb2(args, args_2, args_3, args_4, args_5, args_6, args_7)
        .base
    }
}

impl<T: Copy>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        74,
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627<SimplifiedOptimizationReducer_52fc>,
        V<T>,
        V<WordWithBits<32>>,
        ShiftOp_Kind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_WordRepresentation_const_6_b68fd(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: ShiftOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceShiftContinuation_bf627::<SimplifiedOptimizationReducer_52fc>::new(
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
        args_2: base_Vector_02473<OpIndex>,
        args_3: *const TSCallDescriptor,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceTailCallContinuation_bbf0d::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_151d(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_102_31cc_Lambda {
    #[inline]
    pub unsafe fn call_V_CallTarget_f64b(
        this: *const Self,
        args: V<CallTarget>,
        args_2: OptionalV<LazyFrameState>,
        args_3: base_Vector_02473<OpIndex>,
        args_4: *const TSCallDescriptor,
        args_5: OpEffects,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceCallContinuation_892a3::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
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
        turboshaft_UniformReducerAdapter_ReduceSimd128ExtractLaneContinuation_b9fb7::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_Kind_u8_OpIndex_Kind_u8_const_147_1fa7d(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_42_93ac_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_Kind_OpIndex_Kind_const_63_df00b(
        this: *const Self,
        args: OpIndex,
        args_2: Simd128TestOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSimd128TestContinuation_46313::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Kind_OpIndex_Kind_const_147_be9f9(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_39_cd5e_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_Kind_OpIndex_Kind_const_63_2af2e(
        this: *const Self,
        args: OpIndex,
        args_2: Simd128UnaryOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSimd128UnaryContinuation_ceb23::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_Kind_OpIndex_Kind_const_147_554ce(args, args_2)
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
        turboshaft_UniformReducerAdapter_ReduceSimd128ReplaceLaneContinuation_80efb::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_Kind_u8_OpIndex_OpIndex_Kind_u8_const_147_9b75d(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_38_3905_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_63_45025(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128BinopOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSimd128BinopContinuation_4345b::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_147_9b3f0(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_44_1d43_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_const_63_f48e7(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
        args_4: Simd128TernaryOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSimd128TernaryContinuation_f480d::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_Kind_OpIndex_OpIndex_OpIndex_Kind_const_147_bd830(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_41_ddf5_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_63_b7870(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: Simd128ShiftOp_Kind,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSimd128ShiftContinuation_778c5::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_Kind_OpIndex_OpIndex_Kind_const_147_e93f5(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_159_6e24_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_const_i8_ptr(this: *const Self, args: OpIndex, args_2: *const i8) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStaticAssertContinuation_b5fc7::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_const_i8_ptr_OpIndex_i8_ptr_const_147_d6cbb(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_4_8dd2_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_Vector_OpIndex(
        this: *const Self,
        args: OpIndex,
        args_2: base_Vector_02473<OpIndex>,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceReturnContinuation_36c61::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Vector_OpIndex_OpIndex_Vector_OpIndex_const_147_5fb33(args, args_2)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_6_450f_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_3ae8(
        this: *const Self,
        args: OpIndex,
        args_2: base_Vector_02473<SwitchOp_Case>,
        args_3: *mut Block,
        args_4: BranchHint,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSwitchContinuation_f3b33::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_4aa0(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_187_850f_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_ExternalPointerTagRange(this: *const Self, args: OpIndex, args_2: TagRange) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadExternalPointerContinuation_5a95b::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_ExternalPointerTagRange_OpIndex_ExternalPointerTagRange_const_147_01a7d(args, args_2)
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
        turboshaft_UniformReducerAdapter_ReduceBranchContinuation_e02ab::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_f59e(args, args_2, args_3, args_4)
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
        turboshaft_UniformReducerAdapter_ReduceTrapIfContinuation_f0b55::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_218e(args, args_2, args_3, args_4)
    }
}

impl<const N: usize>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        72,
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<N>>,
        OverflowCheckedUnaryOp_Kind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_Kind_WordRepresentation_const_63_ea321(
        this: *const Self,
        args: OpIndex,
        args_2: OverflowCheckedUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedUnaryContinuation_f71db::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_Kind_WordRepresentation_OpIndex_Kind_WordRepresentation_const_147_317ad(
            args, args_2, args_3,
        )
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_170_5236_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_63_61895(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceNewConsStringContinuation_f9a01::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_OpIndex_const_147_91f90(args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_1845d<
        80,
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<32>>,
        V<T>,
        V<U>,
        RegisterRepresentation,
        BranchHint,
        SelectOp_Implementation,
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
        args_6: SelectOp_Implementation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSelectContinuation_c0f79::<SimplifiedOptimizationReducer_52fc>::new(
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
        turboshaft_UniformReducerAdapter_ReduceDeoptimizeIfContinuation_f8a79::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_f3c6(args, args_2, args_3, args_4)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_78_09fb_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_4baad(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceBitcastWord32PairToFloat64Continuation_4b7ed::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_1bb01(args, args_2)
    }
}

impl<const N: usize>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        70,
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d<
            SimplifiedOptimizationReducer_52fc,
        >,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        OverflowCheckedBinopOp_Kind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_WordRepresentation_const_6_51f2f(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: OverflowCheckedBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceOverflowCheckedBinopContinuation_c5b6d::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .Reduce_OpIndex_OpIndex_9553(args, args_2, args_3, args_4)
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
        turboshaft_UniformReducerAdapter_ReduceWord32PairBinopContinuation_3587b::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_OpIndex_76c1(args, args_2, args_3, args_4, args_5)
    }
}

impl<const N: usize>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_a6e65<
        64,
        turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<N>>,
        V<WordWithBits<N>>,
        WordBinopOp_Kind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_Kind_WordRepresentation_const_6_b5237(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
        args_3: WordBinopOp_Kind,
        args_4: WordRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceWordBinopContinuation_17761::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_OpIndex_db00(args, args_2, args_3, args_4)
    }
}

impl<const N: usize>
    turboshaft_ExplicitTruncationReducer_ReduceOperation_Lambda_63_8a9f5<
        71,
        turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7<SimplifiedOptimizationReducer_52fc>,
        V<WordWithBits<N>>,
        WordUnaryOp_Kind,
        WordRepresentation,
    >
{
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_Kind_WordRepresentation_const_63_364f7(
        this: *const Self,
        args: OpIndex,
        args_2: WordUnaryOp_Kind,
        args_3: WordRepresentation,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceWordUnaryContinuation_284a7::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Kind_WordRepresentation_OpIndex_Kind_WordRepresentation_const_147_1171a(
            args, args_2, args_3,
        )
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_96_5081_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_const_63_f5d77(this: *const Self, args: OpIndex) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceSetStackPointerContinuation_dcfd3::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_const_147_0b7ca(args)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_149_d44c_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_const_63_131a8(this: *const Self, args: OpIndex) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceLoadMessageContinuation_1b55b::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_OpIndex_const_147_59c6e(args)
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
        turboshaft_UniformReducerAdapter_ReduceAllocateContinuation_2172b::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .Reduce_OpIndex_453e(args, args_2, args_3)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_90_82c1_Lambda {
    #[inline]
    pub unsafe fn call_OpIndex_StackCheckKind(this: *const Self, args: OpIndex, args_2: StackCheckKind) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStackPointerGreaterThanContinuation_c6a63::<
            SimplifiedOptimizationReducer_52fc,
        >::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc)
        .turboshaft_Reduce_OpIndex_StackCheckKind_OpIndex_StackCheckKind_const_147_f0106(args, args_2)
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
        turboshaft_UniformReducerAdapter_ReduceNewArrayContinuation_8df7b::<SimplifiedOptimizationReducer_52fc>::new(
            (*this).this_ as *mut SimplifiedOptimizationReducer_52fc,
        )
        .turboshaft_Reduce_OpIndex_Kind_AllocationType_OpIndex_Kind_AllocationType_const_147_0ad26(args, args_2, args_3)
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
        turboshaft_UniformReducerAdapter_ReduceAtomicWord32PairContinuation_973d1::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).Reduce_OpIndex_13d6(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8)
    }
}

impl ExplicitTruncationReducer_14fc_ReduceOperation_153_51a8_Lambda {
    #[inline]
    pub unsafe fn turboshaft_call_OpIndex_OpIndex_OpIndex_OpIndex_const_63_489da(
        this: *const Self,
        args: OpIndex,
        args_2: OpIndex,
    ) -> OpIndex {
        turboshaft_UniformReducerAdapter_ReduceStoreMessageContinuation_c2907::<SimplifiedOptimizationReducer_52fc>::new((*this).this_ as *mut SimplifiedOptimizationReducer_52fc).turboshaft_Reduce_OpIndex_OpIndex_OpIndex_OpIndex_const_147_67c1c(args, args_2)
    }
}
