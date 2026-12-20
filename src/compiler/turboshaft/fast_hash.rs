// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h

use crate::lib::__utility::integer_sequence::integer_sequence_usize_0;
use crate::lib::tuple::tuple;
use crate::src::base::hashing::hash_usize;
use crate::src::base::strong_alias::{LazyDeoptOnThrow, SharedFlag};
use crate::src::base::vector::{Vector_Case, Vector_EffectHandler, Vector_const_OpIndex};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::codegen::bailout_reason::AbortReason;
use crate::src::common::globals::{
    AllocationAlignment, AllocationType, BranchHint, ConvertReceiverMode, CreateArgumentsType, ExternalArrayType,
};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind, StackCheckKind};
use crate::src::compiler::heap_refs::{NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::linkage::CallDescriptor_Kind;
use crate::src::compiler::simplified_operator::{
    ElementsTransition, ElementsTransitionWithMultipleSources, GrowFastElementsMode,
};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{BlockIndex, OpIndex, V_Word32, fast_hash_BlockIndex, fast_hash_OpIndex};
use crate::src::compiler::turboshaft::operations::{
    ArgumentsLengthOp_Kind, ArraySetOp_Kind, AtomicRMWOp_BinOp, AtomicWord32PairOp_Kind, BigIntBinopOp_Kind,
    BigIntComparisonOp_Kind, BigIntUnaryOp_Kind, ChangeOp_Assumption, ChangeOp_Kind, ChangeOrDeoptOp_Kind,
    ComparisonOp_Kind, ConvertJSPrimitiveToUntaggedOp_InputAssumptions, ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp_InputInterpretation, DoubleArrayMinMaxOp_Kind, EffectHandler, FastApiCallParameters,
    FindOrderedHashEntryOp_Kind, FloatBinopOp_Kind, FloatUnaryOp_Kind, FrameConstantOp_Kind, GenericBinopOp_Kind,
    GenericUnopOp_Kind, JSStackCheckOp_Kind, LoadOp_Kind, NewArrayOp_Kind, NumericKind, ObjectIsOp_InputAssumptions,
    ObjectIsOp_Kind, OpEffects, Opcode, OverflowCheckedBinopOp_Kind, OverflowCheckedUnaryOp_Kind, SameValueOp_Mode,
    SelectOp_Implementation, ShiftOp_Kind, Simd128BinopOp_Kind, Simd128ExtractLaneOp_Kind,
    Simd128LaneMemoryOp_LaneKind, Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp_Kind,
    Simd128LoadTransformOp_TransformKind, Simd128ReduceOp_Kind, Simd128ReplaceLaneOp_Kind, Simd128ShiftOp_Kind,
    Simd128ShuffleOp_Kind, Simd128SplatOp_Kind, Simd128TernaryOp_Kind, Simd128TestOp_Kind, Simd128UnaryOp_Kind,
    Simd256BinopOp_Kind, Simd256LoadTransformOp_TransformKind, Simd256ShiftOp_Kind, Simd256SplatOp_Kind,
    Simd256TernaryOp_Kind, Simd256UnaryOp_Kind, Simd256UnpackOp_Kind, StringAtOp_Kind, StringComparisonOp_Kind,
    StringToCaseIntlOp_Kind, StructSetOp_Kind, SwitchOp_Case, TSCallDescriptor, TaggedBitcastOp_Kind,
    TransitionAndStoreArrayElementOp_Kind, TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
    TruncateJSPrimitiveToUntaggedOp_UntaggedKind, TryChangeOp_Kind, Word32PairBinopOp_Kind,
    Word64AddSub128BinopOp_Kind, Word64MulWideOp_Kind, WordBinopDeoptOnOverflowOp_Kind, WordBinopOp_Kind,
    WordUnaryOp_Kind, fast_hash_Case, fast_hash_EffectHandler, fast_hash_TSCallDescriptor,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::types::{Type, fast_hash_Type};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::flags::{CheckMapsFlags, base_Flags_Flag_u32_e813d};
use crate::src::copies::base::hashing::{
    base_hash_Kind_44542, hash_17e8, hash_Block_ptr, hash_BytecodeOffset, hash_CheckMapsFlags, hash_ElementsTransition,
    hash_ExternalPointerTagRange, hash_FeedbackSource, hash_Flags_Flag_u32, hash_FloatRepresentation,
    hash_LazyDeoptOnThrow, hash_MemoryRepresentation, hash_ModuleTypeIndex, hash_NameRef, hash_OpEffects,
    hash_RegisterRepresentation, hash_SharedFlag, hash_TrustedPointerTagRange, hash_V_Word32, hash_ValueType,
    hash_WasmTypeCheckConfig, hash_WeakHomomorphicFixedArrayRef, hash_WordRepresentation, hash_ZoneCompactSet_MapRef,
    hash_bool, hash_const_ArrayType_ptr, hash_const_DeoptimizeParameters_ptr, hash_const_FastApiCallParameters_ptr,
    hash_const_StructType_ptr, hash_const_TSCallDescriptor_ptr, hash_const_WasmGlobal_ptr, hash_const_i8_ptr, hash_i32,
    hash_u16, hash_u32, hash_u8,
};
use crate::src::copies::include::v8_internal::{ExternalPointerTagRange, TrustedPointerTagRange};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_u8_ptr, op_eq___wrap_iter_const_u8_ptr_ref};
use crate::src::copies::lib::__optional::optional::optional_AtomicMemoryOrder;
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize, integer_sequence_usize_0_1, integer_sequence_usize_0_1_2, integer_sequence_usize_0_1_2_3,
    integer_sequence_usize_0_1_2_3_4, integer_sequence_usize_0_1_2_3_4_5, integer_sequence_usize_0_1_2_3_4_5_6,
    integer_sequence_usize_0_1_2_3_4_5_6_7,
};
use crate::src::copies::lib::array::{array_u8_16, array_u8_32};
use crate::src::copies::lib::tuple::{
    __Cr_get_0_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_7fcfd,
    __Cr_get_0_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_cab17,
    __Cr_get_0_Kind_Kind_tuple_Kind_Kind_ref_1094_418ed, __Cr_get_0_Kind_Kind_tuple_Kind_Kind_ref_1094_e8600,
    __Cr_get_0_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_28fd1,
    __Cr_get_0_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_593e5,
    __Cr_get_0_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_ac967,
    __Cr_get_0_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_14d78,
    __Cr_get_0_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_e2ef4,
    __Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_63660,
    __Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_7ef9f,
    __Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_baa5e,
    __Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_d0fbe,
    __Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_f38ca,
    __Cr_get_0_Kind_i32_tuple_Kind_i32_ref_1094_78b0e, __Cr_get_0_Kind_i32_tuple_Kind_i32_ref_1094_7a9e5,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_06514, __Cr_get_0_Kind_tuple_Kind_ref_1094_0f8a0,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_122f6, __Cr_get_0_Kind_tuple_Kind_ref_1094_26e31,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_2eebe, __Cr_get_0_Kind_tuple_Kind_ref_1094_31faa,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_3c689, __Cr_get_0_Kind_tuple_Kind_ref_1094_3f628,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_4593d, __Cr_get_0_Kind_tuple_Kind_ref_1094_4bb8d,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_60fe5, __Cr_get_0_Kind_tuple_Kind_ref_1094_69b40,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_7822b, __Cr_get_0_Kind_tuple_Kind_ref_1094_87424,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_918ce, __Cr_get_0_Kind_tuple_Kind_ref_1094_9319f,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_96072, __Cr_get_0_Kind_tuple_Kind_ref_1094_9efbb,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_a3c94, __Cr_get_0_Kind_tuple_Kind_ref_1094_b0f1f,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_b50fb, __Cr_get_0_Kind_tuple_Kind_ref_1094_e7230,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_ea3cf, __Cr_get_0_Kind_tuple_Kind_ref_1094_f7ef8,
    __Cr_get_0_Kind_tuple_Kind_ref_1094_f92e0, __Cr_get_0_Kind_u8_tuple_Kind_u8_ref_1094_77df7,
    __Cr_get_0_Kind_u8_tuple_Kind_u8_ref_1094_d7ee6, __Cr_get_0_Mode_tuple_Mode_ref_1094_19599,
    __Cr_get_0_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_30d50,
    __Cr_get_0_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_52a44,
    __Cr_get_1_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_1d86d,
    __Cr_get_1_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_8d733,
    __Cr_get_1_Kind_Kind_tuple_Kind_Kind_ref_1094_21b0c, __Cr_get_1_Kind_Kind_tuple_Kind_Kind_ref_1094_7311a,
    __Cr_get_1_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_29fb6,
    __Cr_get_1_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_355bf,
    __Cr_get_1_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_e1990,
    __Cr_get_1_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_268e2,
    __Cr_get_1_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_c9dbe,
    __Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_18900,
    __Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_1fd70,
    __Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_5f4f8,
    __Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_c570b,
    __Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_f10b9,
    __Cr_get_1_Kind_i32_tuple_Kind_i32_ref_1094_02c1c, __Cr_get_1_Kind_i32_tuple_Kind_i32_ref_1094_5da58,
    __Cr_get_1_Kind_u8_tuple_Kind_u8_ref_1094_21cc3, __Cr_get_1_Kind_u8_tuple_Kind_u8_ref_1094_8c75e,
    __Cr_get_1_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_5a527,
    __Cr_get_1_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_5c8c7,
    __Cr_get_2_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_0a021,
    __Cr_get_2_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_5bdeb, __Cr_tuple_Kind_05e19,
    __Cr_tuple_Kind_0c286, __Cr_tuple_Kind_0e8ac, __Cr_tuple_Kind_1b4be, __Cr_tuple_Kind_22bbd, __Cr_tuple_Kind_33f18,
    __Cr_tuple_Kind_48505, __Cr_tuple_Kind_4b1bd, __Cr_tuple_Kind_563b9, __Cr_tuple_Kind_5a63d, __Cr_tuple_Kind_5b1bf,
    __Cr_tuple_Kind_5f01f, __Cr_tuple_Kind_6873d, __Cr_tuple_Kind_6c71e, __Cr_tuple_Kind_72346, __Cr_tuple_Kind_80777,
    __Cr_tuple_Kind_81e81, __Cr_tuple_Kind_8a041, __Cr_tuple_Kind_FloatRepresentation_810fe,
    __Cr_tuple_Kind_FloatRepresentation_ebc3b, __Cr_tuple_Kind_Kind_86261, __Cr_tuple_Kind_Kind_a4ecc,
    __Cr_tuple_Kind_LazyDeoptOnThrow_10efb, __Cr_tuple_Kind_LazyDeoptOnThrow_1692b,
    __Cr_tuple_Kind_LazyDeoptOnThrow_78fd2, __Cr_tuple_Kind_TransformKind_i32_586b8,
    __Cr_tuple_Kind_TransformKind_i32_b93b0, __Cr_tuple_Kind_WordRepresentation_0499e,
    __Cr_tuple_Kind_WordRepresentation_277d2, __Cr_tuple_Kind_WordRepresentation_2ae12,
    __Cr_tuple_Kind_WordRepresentation_6e833, __Cr_tuple_Kind_WordRepresentation_a6ea7, __Cr_tuple_Kind_ae85e,
    __Cr_tuple_Kind_c5b21, __Cr_tuple_Kind_e7b43, __Cr_tuple_Kind_e85de, __Cr_tuple_Kind_eac9e, __Cr_tuple_Kind_f31ea,
    __Cr_tuple_Kind_f707a, __Cr_tuple_Kind_i32_0c2ac, __Cr_tuple_Kind_i32_6d9b6, __Cr_tuple_Kind_u8_a0bba,
    __Cr_tuple_Kind_u8_c2944, __Cr_tuple_Mode_45cdb, __Cr_tuple_UntaggedKind_InputAssumptions_7214e,
    __Cr_tuple_UntaggedKind_InputAssumptions_b551d, get_0_07b0, get_0_326d, get_0_44dc, get_0_466e, get_0_6155,
    get_0_6bef, get_0_6d15, get_0_6fcf, get_0_84ef, get_0_AbortReason_1094, get_0_AllocationType_3bb9,
    get_0_AtomicMemoryOrder_1094, get_0_BinOp_09d5, get_0_BinOp_9090, get_0_BinOp_df3b, get_0_Block_ptr_2738,
    get_0_Block_ptr_Block_ptr_BranchHint_1094, get_0_Block_ptr_bool_1094, get_0_CheckForNull_SharedFlag,
    get_0_Conversion_LazyDeoptOnThrow_1094, get_0_ConvertReceiverMode_1094, get_0_CreateArgumentsType_i32_1094,
    get_0_ElementsKind_1094, get_0_ElementsTransition_1094, get_0_ExternalArrayType_1094,
    get_0_ExternalPointerTagRange_1094, get_0_FeedbackSource_1094, get_0_Handle_FeedbackCell_1094,
    get_0_JSPrimitiveKind_FeedbackSource_1094, get_0_Kind_0fec, get_0_Kind_361a, get_0_Kind_71c8, get_0_Kind_835b,
    get_0_Kind_AllocationType_1094, get_0_Kind_InputAssumptions_1094, get_0_Kind_RegisterRepresentation_1094,
    get_0_Kind_ae92, get_0_Kind_array_u8_16_1094, get_0_Kind_c91d, get_0_Kind_e405, get_0_Kind_e9a5,
    get_0_Kind_u8_u8_1094, get_0_LazyDeoptOnThrow_1094, get_0_Mode_Kind_LaneKind_u8_i32_1094,
    get_0_ModuleTypeIndex_1094, get_0_NameRef_d128, get_0_NodeType_1094, get_0_NumericKind_d096, get_0_OpEffects_bool,
    get_0_RegisterRepresentation_1094, get_0_RootIndex_1094, get_0_SharedFlag_bool_1094, get_0_StackCheckKind_1094,
    get_0_TrapId, get_0_ValueType_1094, get_0_ValueType_TrapId, get_0_ValueType_e6aa, get_0_Vector_Case_7d0f,
    get_0_WasmTypeCheckConfig, get_0_ZoneCompactSet_MapRef_1094, get_0_array_u8_16_1094, get_0_array_u8_32_1094,
    get_0_b0df, get_0_b177, get_0_bool_1094, get_0_bool_TrapId, get_0_c727, get_0_const_ArrayType_ptr_1094,
    get_0_const_DeoptimizeParameters_ptr_1094, get_0_const_TSCallDescriptor_ptr, get_0_const_WasmGlobal_ptr_1094,
    get_0_const_i8_ptr_1094, get_0_dc54, get_0_de85, get_0_ea36, get_0_i32_1094, get_0_i32_b11c,
    get_0_i32_i32_bool_1094, get_0_u16_RegisterRepresentation_1094, get_0_u32_1094, get_0_u8_1094, get_0_usize_1094,
    get_0_usize_NameRef_6f16, get_1_08fb, get_1_1a04, get_1_262f, get_1_5f99, get_1_702b, get_1_8777, get_1_8fe3,
    get_1_9c24, get_1_AllocationType_5131, get_1_BinOp_8d76, get_1_BinOp_c06d, get_1_BinOp_c2c1, get_1_Block_ptr_93c3,
    get_1_Block_ptr_Block_ptr_BranchHint_1094, get_1_Block_ptr_bool_1094, get_1_CheckForNull_SharedFlag,
    get_1_Conversion_LazyDeoptOnThrow_1094, get_1_CreateArgumentsType_i32_1094,
    get_1_JSPrimitiveKind_FeedbackSource_1094, get_1_Kind_19db, get_1_Kind_8518, get_1_Kind_8c7b, get_1_Kind_9d93,
    get_1_Kind_AllocationType_1094, get_1_Kind_InputAssumptions_1094, get_1_Kind_RegisterRepresentation_1094,
    get_1_Kind_a792, get_1_Kind_array_u8_16_1094, get_1_Kind_cace, get_1_Kind_cad4, get_1_Kind_f3e3,
    get_1_Kind_u8_u8_1094, get_1_Mode_Kind_LaneKind_u8_i32_1094, get_1_NameRef_8a72, get_1_NumericKind_3fa5,
    get_1_OpEffects_bool, get_1_SharedFlag_bool_1094, get_1_ValueType_2306, get_1_ValueType_TrapId,
    get_1_Vector_Case_e207, get_1_b558, get_1_bbca, get_1_bool_TrapId, get_1_cffb, get_1_db98, get_1_e0cd, get_1_f9fc,
    get_1_i32_e4fa, get_1_i32_i32_bool_1094, get_1_u16_RegisterRepresentation_1094, get_1_usize_NameRef_da92,
    get_2_20fd, get_2_2960, get_2_3636, get_2_3828, get_2_3ebe, get_2_4ba6, get_2_9324, get_2_95ed, get_2_BinOp_17c1,
    get_2_BinOp_8cd7, get_2_BinOp_be68, get_2_Block_ptr_5076, get_2_Block_ptr_Block_ptr_BranchHint_1094,
    get_2_Kind_26ce, get_2_Kind_4d93, get_2_Kind_4e05, get_2_Kind_7823, get_2_Kind_b5cd, get_2_Kind_c932,
    get_2_Kind_cc4b, get_2_Kind_e693, get_2_Kind_u8_u8_1094, get_2_Mode_Kind_LaneKind_u8_i32_1094, get_2_NameRef_e327,
    get_2_ValueType_576a, get_2_Vector_Case_6247, get_2_b143, get_2_c2a7, get_2_d7e5, get_2_i32_746a,
    get_2_i32_i32_bool_1094, get_2_usize_NameRef_0a77, get_3_2ccd, get_3_3592, get_3_88a2, get_3_9c36,
    get_3_BinOp_2b1d, get_3_BinOp_396f, get_3_BinOp_f278, get_3_Kind_1bcf, get_3_Kind_3fee, get_3_Kind_6c9b,
    get_3_Kind_7f01, get_3_Mode_Kind_LaneKind_u8_i32_1094, get_3_NameRef_a056, get_3_ValueType_351d, get_3_bb41,
    get_3_usize_NameRef_95e8, get_4_BinOp_5d70, get_4_BinOp_ab34, get_4_Kind_732c, get_4_Kind_efd2,
    get_4_Mode_Kind_LaneKind_u8_i32_1094, get_4_NameRef_211a, get_4_ValueType_114d, get_4_cd13, get_4_f5dd,
    get_4_usize_NameRef_298c, get_5_0213, get_5_BinOp_2904, get_5_Kind_0f77, get_5_d9d6, get_6_Kind_b8a2, get_6_fc88,
    get_7_Kind_d8fe, tuple_01ab, tuple_0317, tuple_0ef5, tuple_28dc, tuple_3f4e, tuple_71b1, tuple_919a,
    tuple_AbortReason, tuple_AllocationType_c697, tuple_AtomicMemoryOrder, tuple_BinOp_5d39,
    tuple_BinOp_ValueType_f902, tuple_BinOp_b903, tuple_Block_ptr_3aa7, tuple_Block_ptr_Block_ptr_BranchHint,
    tuple_Block_ptr_bool, tuple_CheckForNull_SharedFlag, tuple_Conversion_LazyDeoptOnThrow, tuple_ConvertReceiverMode,
    tuple_CreateArgumentsType_i32, tuple_ElementsKind, tuple_ElementsTransition, tuple_ExternalArrayType,
    tuple_ExternalPointerTagRange, tuple_FeedbackSource, tuple_Handle_FeedbackCell, tuple_JSPrimitiveKind_240d,
    tuple_JSPrimitiveKind_FeedbackSource, tuple_JSPrimitiveKind_e58c, tuple_Kind_2c52, tuple_Kind_3350,
    tuple_Kind_587f, tuple_Kind_5b85, tuple_Kind_AllocationType, tuple_Kind_Assumption_ca6c,
    tuple_Kind_InputAssumptions, tuple_Kind_RegisterRepresentation, tuple_Kind_TrustedPointerTagRange_i32,
    tuple_Kind_array_u8_16, tuple_Kind_b784, tuple_Kind_d70f, tuple_Kind_u8_u8, tuple_LazyDeoptOnThrow,
    tuple_Mode_Kind_LaneKind_u8_i32, tuple_ModuleTypeIndex, tuple_NameRef_98d9, tuple_NodeType,
    tuple_NumericKind_FloatRepresentation, tuple_OpEffects_bool, tuple_RegisterRepresentation,
    tuple_RegisterRepresentation_Type_bool, tuple_RootIndex, tuple_SharedFlag_bool, tuple_StackCheckKind, tuple_TrapId,
    tuple_ValueType, tuple_ValueType_TrapId, tuple_ValueType_e5b7, tuple_Vector_Case_Block_ptr_BranchHint,
    tuple_WasmTypeCheckConfig, tuple_ZoneCompactSet_MapRef, tuple_a1a0, tuple_array_u8_16, tuple_array_u8_32,
    tuple_bool, tuple_bool_TrapId, tuple_c060, tuple_const_ArrayType_ptr, tuple_const_DeoptimizeParameters_ptr,
    tuple_const_TSCallDescriptor_ptr, tuple_const_WasmGlobal_ptr, tuple_const_i8_ptr, tuple_d707, tuple_dd07,
    tuple_fbcc, tuple_i32, tuple_i32_5ef2, tuple_i32_i32_bool, tuple_u16_RegisterRepresentation, tuple_u32, tuple_u8,
    tuple_usize, tuple_usize_NameRef_d430,
};
use crate::src::handles::handles::Handle_FeedbackCell;
use crate::src::handles::maybe_handles::MaybeHandle_Map;
use crate::src::maglev::maglev_node_type::NodeType;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::objects::Object_Conversion;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_module::WasmGlobal;
use crate::src::zone::zone_compact_set::ZoneCompactSet_MapRef;

#[inline(always)]
pub unsafe fn fast_hash_combine() -> usize { 0 }

#[inline(always)]
pub unsafe fn fast_hash_combine_usize(acc: usize) -> usize { acc }

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize(acc: usize, value: usize) -> usize {
    17usize.wrapping_mul(acc).wrapping_add(value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_const_DeoptimizeParameters_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_const_FastApiCallParameters_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_const_TSCallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_const_ArrayType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_const_StructType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_const_WasmGlobal_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Flags_Flag_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_CheckMapsFlags {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_LazyDeoptOnThrow {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_AbortReason {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_AllocationAlignment {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_AllocationType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_AtomicMemoryOrder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_BranchHint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_BytecodeOffset {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_CodeEntrypointTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ConvertReceiverMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_CreateArgumentsType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ExternalArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Conversion {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_RootIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ExternalPointerTagRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_TrustedPointerTagRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_TrustedPointerTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ZoneCompactSet_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_66ddb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_CheckForMinusZeroMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_CheckForNull {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ElementsTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_2dab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_GrowFastElementsMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_MemoryAccessKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_NameRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_StackCheckKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_WasmTypeCheckConfig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_WeakHomomorphicFixedArrayRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_WriteBarrierKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_29957 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_cebde {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_BinOp {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_867f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_56928 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_8d69d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_32988 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Assumption {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_edfd4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_3e36b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_17989 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_InputAssumptions_e7bba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_UntaggedKind_01abf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_JSPrimitiveKind_07924 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_UntaggedKind_8beea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_f83b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_InputInterpretation_6c755 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_JSPrimitiveKind_cb0b9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_InputInterpretation_9a5b6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_c9d8d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_078fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_0ed5b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_FloatRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_53686 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_be2da {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_9d4a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_c5616 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_9ad18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_cf330 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_MemoryRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_9157c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_NumericKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_InputAssumptions_16a01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_c87f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_OpEffects {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Opcode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_4b5a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_44397 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_RegisterRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Mode_8bb88 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Implementation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_36111 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_e1119 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_5bdac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_LaneKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Mode_f6373 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_d304e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_TransformKind_c418e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_d7f37 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_07161 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_314a1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_b64d3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_45428 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_24c75 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_383e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_a0696 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_2afc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_TransformKind_f5049 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_0a474 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_221c1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_3f90b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_07476 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_7a388 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_c353e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_41ac1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_8a6b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_19431 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_389c0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_90336 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_InputAssumptions_bf838 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_UntaggedKind_98589 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_5dbdc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_V_Word32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_e8668 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_9667f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_5c832 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_7b21c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_557e9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_WordRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_Kind_48b7f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_NodeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ModuleTypeIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_ValueType {
    pub _empty: u8,
}

impl fast_hash_bool {
    #[inline]
    pub unsafe fn call(self, v: bool) -> usize { rt::zeroed!(hash_bool).call(v) }
}

impl fast_hash_const_i8_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const i8) -> usize { rt::zeroed!(hash_const_i8_ptr).call(v) }
}

impl fast_hash_const_DeoptimizeParameters_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const DeoptimizeParameters) -> usize {
        rt::zeroed!(hash_const_DeoptimizeParameters_ptr).call(v)
    }
}

impl fast_hash_const_FastApiCallParameters_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const FastApiCallParameters) -> usize {
        rt::zeroed!(hash_const_FastApiCallParameters_ptr).call(v)
    }
}

impl fast_hash_const_TSCallDescriptor_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const TSCallDescriptor) -> usize {
        rt::zeroed!(hash_const_TSCallDescriptor_ptr).call(v)
    }
}

impl fast_hash_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const ArrayType) -> usize { rt::zeroed!(hash_const_ArrayType_ptr).call(v) }
}

impl fast_hash_const_StructType_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const StructType) -> usize { rt::zeroed!(hash_const_StructType_ptr).call(v) }
}

impl fast_hash_const_WasmGlobal_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const WasmGlobal) -> usize { rt::zeroed!(hash_const_WasmGlobal_ptr).call(v) }
}

impl fast_hash_i32 {
    #[inline]
    pub unsafe fn call(self, v: i32) -> usize { rt::zeroed!(hash_i32).call(v) }
}

impl fast_hash_u8 {
    #[inline]
    pub unsafe fn call(self, v: u8) -> usize { rt::zeroed!(hash_u8).call(v) }
}

impl fast_hash_u32 {
    #[inline]
    pub unsafe fn call(self, v: u32) -> usize { rt::zeroed!(hash_u32).call(v) }
}

impl fast_hash_usize {
    #[inline]
    pub unsafe fn call(self, v: usize) -> usize { rt::zeroed!(hash_usize).call(v) }
}

impl fast_hash_u16 {
    #[inline]
    pub unsafe fn call(self, v: u16) -> usize { rt::zeroed!(hash_u16).call(v) }
}

impl fast_hash_Flags_Flag_u32 {
    #[inline]
    pub unsafe fn call(self, v: base_Flags_Flag_u32_e813d) -> usize { rt::zeroed!(hash_Flags_Flag_u32).call(v) }
}

impl fast_hash_CheckMapsFlags {
    #[inline]
    pub unsafe fn call(self, v: CheckMapsFlags) -> usize { rt::zeroed!(hash_CheckMapsFlags).call(v) }
}

impl fast_hash_SharedFlag {
    #[inline]
    pub unsafe fn call(self, v: *const SharedFlag) -> usize { rt::zeroed!(hash_SharedFlag).call(v) }
}

impl fast_hash_LazyDeoptOnThrow {
    #[inline]
    pub unsafe fn call(self, v: *const LazyDeoptOnThrow) -> usize { rt::zeroed!(hash_LazyDeoptOnThrow).call(v) }
}

impl fast_hash_AbortReason {
    #[inline]
    pub unsafe fn call(self, v: AbortReason) -> usize { v as usize }
}

impl fast_hash_AllocationAlignment {
    #[inline]
    pub unsafe fn call(self, v: AllocationAlignment) -> usize { v as usize }
}

impl fast_hash_AllocationType {
    #[inline]
    pub unsafe fn call(self, v: AllocationType) -> usize { v as usize }
}

impl fast_hash_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn call(self, v: AtomicMemoryOrder) -> usize { v as usize }
}

impl fast_hash_BranchHint {
    #[inline]
    pub unsafe fn call(self, v: BranchHint) -> usize { v as usize }
}

impl fast_hash_BytecodeOffset {
    #[inline]
    pub unsafe fn call(self, v: BytecodeOffset) -> usize { rt::zeroed!(hash_BytecodeOffset).call(v) }
}

impl fast_hash_CodeEntrypointTag {
    #[inline]
    pub unsafe fn call(self, v: CodeEntrypointTag) -> usize { v }
}

impl fast_hash_ConvertReceiverMode {
    #[inline]
    pub unsafe fn call(self, v: ConvertReceiverMode) -> usize { v as usize }
}

impl fast_hash_CreateArgumentsType {
    #[inline]
    pub unsafe fn call(self, v: CreateArgumentsType) -> usize { v as usize }
}

impl fast_hash_ElementsKind {
    #[inline]
    pub unsafe fn call(self, v: ElementsKind) -> usize { v as usize }
}

impl fast_hash_ExternalArrayType {
    #[inline]
    pub unsafe fn call(self, v: ExternalArrayType) -> usize { v as usize }
}

impl fast_hash_Conversion {
    #[inline]
    pub unsafe fn call(self, v: Object_Conversion) -> usize { v as usize }
}

impl fast_hash_RootIndex {
    #[inline]
    pub unsafe fn call(self, v: RootIndex) -> usize { v as usize }
}

impl fast_hash_ExternalPointerTagRange {
    #[inline]
    pub unsafe fn call(self, v: ExternalPointerTagRange) -> usize { rt::zeroed!(hash_ExternalPointerTagRange).call(v) }
}

impl fast_hash_TrustedPointerTagRange {
    #[inline]
    pub unsafe fn call(self, v: TrustedPointerTagRange) -> usize { rt::zeroed!(hash_TrustedPointerTagRange).call(v) }
}

impl fast_hash_TrustedPointerTag {
    #[inline]
    pub unsafe fn call(self, v: TrustedPointerTag) -> usize { v as usize }
}

impl fast_hash_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn call(self, v: ZoneCompactSet_MapRef) -> usize { rt::zeroed!(hash_ZoneCompactSet_MapRef).call(v) }
}

impl turboshaft_fast_hash_Kind_66ddb {
    #[inline]
    pub unsafe fn call(self, v: CallDescriptor_Kind) -> usize { v as usize }
}

impl fast_hash_CheckForMinusZeroMode {
    #[inline]
    pub unsafe fn call(self, v: CheckForMinusZeroMode) -> usize { v as usize }
}

impl fast_hash_CheckForNull {
    #[inline]
    pub unsafe fn call(self, v: CheckForNull) -> usize { v as usize }
}

impl fast_hash_ElementsTransition {
    #[inline]
    pub unsafe fn call(self, v: *const ElementsTransition) -> usize { rt::zeroed!(hash_ElementsTransition).call(v) }
}

impl fast_hash_2dab {
    #[inline]
    pub unsafe fn call(self, v: *const ElementsTransitionWithMultipleSources) -> usize {
        rt::zeroed!(hash_17e8).call(v)
    }
}

impl fast_hash_FeedbackSource {
    #[inline]
    pub unsafe fn call(self, v: *const FeedbackSource) -> usize { rt::zeroed!(hash_FeedbackSource).call(v) }
}

impl fast_hash_GrowFastElementsMode {
    #[inline]
    pub unsafe fn call(self, v: GrowFastElementsMode) -> usize { v as usize }
}

impl fast_hash_MemoryAccessKind {
    #[inline]
    pub unsafe fn call(self, v: MemoryAccessKind) -> usize { v as usize }
}

impl fast_hash_NameRef {
    #[inline]
    pub unsafe fn call(self, v: *const NameRef) -> usize { rt::zeroed!(hash_NameRef).call(v) }
}

impl fast_hash_StackCheckKind {
    #[inline]
    pub unsafe fn call(self, v: StackCheckKind) -> usize { v as usize }
}

impl fast_hash_TrapId {
    #[inline]
    pub unsafe fn call(self, v: TrapId) -> usize { v as usize }
}

impl fast_hash_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn call(self, v: *const WasmTypeCheckConfig) -> usize { rt::zeroed!(hash_WasmTypeCheckConfig).call(v) }
}

impl fast_hash_WeakHomomorphicFixedArrayRef {
    #[inline]
    pub unsafe fn call(self, v: *const WeakHomomorphicFixedArrayRef) -> usize {
        rt::zeroed!(hash_WeakHomomorphicFixedArrayRef).call(v)
    }
}

impl fast_hash_WriteBarrierKind {
    #[inline]
    pub unsafe fn call(self, v: WriteBarrierKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_29957 {
    #[inline]
    pub unsafe fn call(self, v: ArgumentsLengthOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_cebde {
    #[inline]
    pub unsafe fn call(self, v: ArraySetOp_Kind) -> usize { v as usize }
}

impl fast_hash_BinOp {
    #[inline]
    pub unsafe fn call(self, v: AtomicRMWOp_BinOp) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_867f7 {
    #[inline]
    pub unsafe fn call(self, v: AtomicWord32PairOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_56928 {
    #[inline]
    pub unsafe fn call(self, v: BigIntBinopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_8d69d {
    #[inline]
    pub unsafe fn call(self, v: BigIntComparisonOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_32988 {
    #[inline]
    pub unsafe fn call(self, v: BigIntUnaryOp_Kind) -> usize { v as usize }
}

impl fast_hash_Block_ptr {
    #[inline]
    pub unsafe fn call(self, v: *mut Block) -> usize { rt::zeroed!(hash_Block_ptr).call(v) }
}

impl fast_hash_Assumption {
    #[inline]
    pub unsafe fn call(self, v: ChangeOp_Assumption) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_edfd4 {
    #[inline]
    pub unsafe fn call(self, v: ChangeOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_3e36b {
    #[inline]
    pub unsafe fn call(self, v: ChangeOrDeoptOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_17989 {
    #[inline]
    pub unsafe fn call(self, v: ComparisonOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_InputAssumptions_e7bba {
    #[inline]
    pub unsafe fn call(self, v: ConvertJSPrimitiveToUntaggedOp_InputAssumptions) -> usize { v as usize }
}

impl turboshaft_fast_hash_UntaggedKind_01abf {
    #[inline]
    pub unsafe fn call(self, v: ConvertJSPrimitiveToUntaggedOp_UntaggedKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_JSPrimitiveKind_07924 {
    #[inline]
    pub unsafe fn call(self, v: ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_UntaggedKind_8beea {
    #[inline]
    pub unsafe fn call(self, v: ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_f83b2 {
    #[inline]
    pub unsafe fn call(self, v: ConvertOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_InputInterpretation_6c755 {
    #[inline]
    pub unsafe fn call(self, v: ConvertUntaggedToJSPrimitiveOp_InputInterpretation) -> usize { v as usize }
}

impl turboshaft_fast_hash_JSPrimitiveKind_cb0b9 {
    #[inline]
    pub unsafe fn call(self, v: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_InputInterpretation_9a5b6 {
    #[inline]
    pub unsafe fn call(self, v: ConvertWordToSmiOrDeoptOp_InputInterpretation) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_c9d8d {
    #[inline]
    pub unsafe fn call(self, v: DoubleArrayMinMaxOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_078fd {
    #[inline]
    pub unsafe fn call(self, v: FindOrderedHashEntryOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_0ed5b {
    #[inline]
    pub unsafe fn call(self, v: FloatBinopOp_Kind) -> usize { v as usize }
}

impl fast_hash_FloatRepresentation {
    #[inline]
    pub unsafe fn call(self, v: FloatRepresentation) -> usize { rt::zeroed!(hash_FloatRepresentation).call(v) }
}

impl turboshaft_fast_hash_Kind_53686 {
    #[inline]
    pub unsafe fn call(self, v: FloatUnaryOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_be2da {
    #[inline]
    pub unsafe fn call(self, v: FrameConstantOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_9d4a7 {
    #[inline]
    pub unsafe fn call(self, v: GenericBinopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_c5616 {
    #[inline]
    pub unsafe fn call(self, v: GenericUnopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_9ad18 {
    #[inline]
    pub unsafe fn call(self, v: JSStackCheckOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_cf330 {
    #[inline]
    pub unsafe fn call(self, v: LoadOp_Kind) -> usize { rt::zeroed!(base_hash_Kind_44542).call(v) }
}

impl fast_hash_MemoryRepresentation {
    #[inline]
    pub unsafe fn call(self, v: MemoryRepresentation) -> usize { rt::zeroed!(hash_MemoryRepresentation).call(v) }
}

impl turboshaft_fast_hash_Kind_9157c {
    #[inline]
    pub unsafe fn call(self, v: NewArrayOp_Kind) -> usize { v as usize }
}

impl fast_hash_NumericKind {
    #[inline]
    pub unsafe fn call(self, v: NumericKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_InputAssumptions_16a01 {
    #[inline]
    pub unsafe fn call(self, v: ObjectIsOp_InputAssumptions) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_c87f1 {
    #[inline]
    pub unsafe fn call(self, v: ObjectIsOp_Kind) -> usize { v as usize }
}

impl fast_hash_OpEffects {
    #[inline]
    pub unsafe fn call(self, v: OpEffects) -> usize { rt::zeroed!(hash_OpEffects).call(v) }
}

impl fast_hash_Opcode {
    #[inline]
    pub unsafe fn call(self, v: Opcode) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_4b5a3 {
    #[inline]
    pub unsafe fn call(self, v: OverflowCheckedBinopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_44397 {
    #[inline]
    pub unsafe fn call(self, v: OverflowCheckedUnaryOp_Kind) -> usize { v as usize }
}

impl fast_hash_RegisterRepresentation {
    #[inline]
    pub unsafe fn call(self, v: RegisterRepresentation) -> usize { rt::zeroed!(hash_RegisterRepresentation).call(v) }
}

impl turboshaft_fast_hash_Mode_8bb88 {
    #[inline]
    pub unsafe fn call(self, v: SameValueOp_Mode) -> usize { v as usize }
}

impl fast_hash_Implementation {
    #[inline]
    pub unsafe fn call(self, v: SelectOp_Implementation) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_36111 {
    #[inline]
    pub unsafe fn call(self, v: ShiftOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_e1119 {
    #[inline]
    pub unsafe fn call(self, v: Simd128BinopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_5bdac {
    #[inline]
    pub unsafe fn call(self, v: Simd128ExtractLaneOp_Kind) -> usize { v as usize }
}

impl fast_hash_LaneKind {
    #[inline]
    pub unsafe fn call(self, v: Simd128LaneMemoryOp_LaneKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Mode_f6373 {
    #[inline]
    pub unsafe fn call(self, v: Simd128LaneMemoryOp_Mode) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_d304e {
    #[inline]
    pub unsafe fn call(self, v: Simd128LoadPairDeinterleaveOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_TransformKind_c418e {
    #[inline]
    pub unsafe fn call(self, v: Simd128LoadTransformOp_TransformKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_d7f37 {
    #[inline]
    pub unsafe fn call(self, v: Simd128ReduceOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_07161 {
    #[inline]
    pub unsafe fn call(self, v: Simd128ReplaceLaneOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_314a1 {
    #[inline]
    pub unsafe fn call(self, v: Simd128ShiftOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_b64d3 {
    #[inline]
    pub unsafe fn call(self, v: Simd128ShuffleOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_45428 {
    #[inline]
    pub unsafe fn call(self, v: Simd128SplatOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_24c75 {
    #[inline]
    pub unsafe fn call(self, v: Simd128TernaryOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_383e5 {
    #[inline]
    pub unsafe fn call(self, v: Simd128TestOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_a0696 {
    #[inline]
    pub unsafe fn call(self, v: Simd128UnaryOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_2afc9 {
    #[inline]
    pub unsafe fn call(self, v: Simd256BinopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_TransformKind_f5049 {
    #[inline]
    pub unsafe fn call(self, v: Simd256LoadTransformOp_TransformKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_0a474 {
    #[inline]
    pub unsafe fn call(self, v: Simd256ShiftOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_221c1 {
    #[inline]
    pub unsafe fn call(self, v: Simd256SplatOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_3f90b {
    #[inline]
    pub unsafe fn call(self, v: Simd256TernaryOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_07476 {
    #[inline]
    pub unsafe fn call(self, v: Simd256UnaryOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_7a388 {
    #[inline]
    pub unsafe fn call(self, v: Simd256UnpackOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_c353e {
    #[inline]
    pub unsafe fn call(self, v: StringAtOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_41ac1 {
    #[inline]
    pub unsafe fn call(self, v: StringComparisonOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_8a6b0 {
    #[inline]
    pub unsafe fn call(self, v: StringToCaseIntlOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_19431 {
    #[inline]
    pub unsafe fn call(self, v: StructSetOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_389c0 {
    #[inline]
    pub unsafe fn call(self, v: TaggedBitcastOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_90336 {
    #[inline]
    pub unsafe fn call(self, v: TransitionAndStoreArrayElementOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_InputAssumptions_bf838 {
    #[inline]
    pub unsafe fn call(self, v: TruncateJSPrimitiveToUntaggedOp_InputAssumptions) -> usize { v as usize }
}

impl turboshaft_fast_hash_UntaggedKind_98589 {
    #[inline]
    pub unsafe fn call(self, v: TruncateJSPrimitiveToUntaggedOp_UntaggedKind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_5dbdc {
    #[inline]
    pub unsafe fn call(self, v: TryChangeOp_Kind) -> usize { v as usize }
}

impl fast_hash_V_Word32 {
    #[inline]
    pub unsafe fn call(self, v: V_Word32) -> usize { rt::zeroed!(hash_V_Word32).call(v) }
}

impl turboshaft_fast_hash_Kind_e8668 {
    #[inline]
    pub unsafe fn call(self, v: Word32PairBinopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_9667f {
    #[inline]
    pub unsafe fn call(self, v: Word64AddSub128BinopOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_5c832 {
    #[inline]
    pub unsafe fn call(self, v: Word64MulWideOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_7b21c {
    #[inline]
    pub unsafe fn call(self, v: WordBinopDeoptOnOverflowOp_Kind) -> usize { v as usize }
}

impl turboshaft_fast_hash_Kind_557e9 {
    #[inline]
    pub unsafe fn call(self, v: WordBinopOp_Kind) -> usize { v as usize }
}

impl fast_hash_WordRepresentation {
    #[inline]
    pub unsafe fn call(self, v: WordRepresentation) -> usize { rt::zeroed!(hash_WordRepresentation).call(v) }
}

impl turboshaft_fast_hash_Kind_48b7f {
    #[inline]
    pub unsafe fn call(self, v: WordUnaryOp_Kind) -> usize { v as usize }
}

impl fast_hash_NodeType {
    #[inline]
    pub unsafe fn call(self, v: NodeType) -> usize { v as usize }
}

impl fast_hash_ModuleTypeIndex {
    #[inline]
    pub unsafe fn call(self, v: ModuleTypeIndex) -> usize { rt::zeroed!(hash_ModuleTypeIndex).call(v) }
}

impl fast_hash_ValueType {
    #[inline]
    pub unsafe fn call(self, v: ValueType) -> usize { rt::zeroed!(hash_ValueType).call(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_optional_AtomicMemoryOrder {
    pub _empty: u8,
}

impl fast_hash_optional_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn call(self, v: *const optional_AtomicMemoryOrder) -> usize {
        if (*v).base.base.base.base.base.has_value() {
            (rt::zeroed!(fast_hash_AtomicMemoryOrder).call(*optional_AtomicMemoryOrder::op_deref_const(v)) << 1)
                .wrapping_add(1)
        } else {
            0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_bool_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_0fed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_e317 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_b60f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_const_TSCallDescriptor_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_3d43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_const_ArrayType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_5bca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_e26a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_b8d5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_const_WasmGlobal_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_i32_i32_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_bda1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_array_u8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_array_u8_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_e865 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_u16_RegisterRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_SharedFlag_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_LazyDeoptOnThrow {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_da05 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_AbortReason {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_0d24 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_AtomicMemoryOrder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ConvertReceiverMode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_CreateArgumentsType_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ElementsKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ExternalArrayType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Handle_FeedbackCell {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_14a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_RootIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ExternalPointerTagRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_4835 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ZoneCompactSet_MapRef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_CheckForNull_SharedFlag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ElementsTransition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_5644 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_FeedbackSource {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_f8e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_3be7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_StackCheckKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_WasmTypeCheckConfig {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_i32_0e6f7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_38d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_a264 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_4749 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_i32_80a5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_a1480 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_d6422 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_8687b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Block_ptr_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_4b57 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_f682 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_b20f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_96a7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_373b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_b80c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_5304 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_771e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_Kind_54a12 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_5183 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_dfb9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_38651 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_FloatRepresentation_6e2c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_FloatRepresentation_8ffc1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_f8a43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_78b4c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_7927d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_49441 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_48e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_0dc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_2d2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_Kind_a8e87 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_TransformKind_i32_debe4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_TransformKind_i32_cb7b2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Kind_AllocationType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_0fe0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Kind_InputAssumptions {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_OpEffects_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_WordRepresentation_b99af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_WordRepresentation_b53eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_2cbe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_de77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_4fd5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_fa18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_RegisterRepresentation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Mode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_WordRepresentation_d832f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_b2e9c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_u8_bb4ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Mode_Kind_LaneKind_u8_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_c38e3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Kind_u8_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_u8_04aef {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_4c87d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_Kind_array_u8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_b65f6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_941a8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_5ed6b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_c337a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_13bc1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_a5806 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_b4491 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_8dcfe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_5bd43 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_41bd8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_fdf31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_79dc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_e4fd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_1899 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_bf21 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_4991 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_55e01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_0f605 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_55c01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_53fb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_WordRepresentation_065e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_tuple_Kind_WordRepresentation_b23c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_NodeType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ModuleTypeIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_97f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ValueType_TrapId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_tuple_ValueType {
    pub _empty: u8,
}

impl fast_hash_tuple {
    #[inline]
    pub unsafe fn call(self, v: tuple) -> usize { self.impl_(v, rt::zeroed!(integer_sequence_usize)) }
}

impl fast_hash_tuple_bool_TrapId {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_bool_TrapId) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_bool {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_bool) -> usize { self.impl__0(v, rt::zeroed!(integer_sequence_usize_0)) }
}

impl fast_hash_tuple_const_i8_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_const_i8_ptr) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_0fed {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_const_DeoptimizeParameters_ptr) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_e317 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_919a) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_b60f {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_0317) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_const_TSCallDescriptor_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_const_TSCallDescriptor_ptr) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_3d43 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_c060) -> usize {
        self.impl__0_1_2_3(v, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl fast_hash_tuple_const_ArrayType_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_const_ArrayType_ptr) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_5bca {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_3f4e) -> usize {
        self.impl__0_1_2_3_4_5(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
    }
}

impl fast_hash_e26a {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_a1a0) -> usize {
        self.impl__0_1_2_3_4_5_6(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6))
    }
}

impl fast_hash_b8d5 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_d707) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_const_WasmGlobal_ptr {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_const_WasmGlobal_ptr) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_i32_i32_bool {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_i32_i32_bool) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_bda1 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_i32_5ef2) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_tuple_i32 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_i32) -> usize { self.impl__0(v, rt::zeroed!(integer_sequence_usize_0)) }
}

impl fast_hash_tuple_array_u8_16 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_array_u8_16) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_array_u8_32 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_array_u8_32) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_u8 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_u8) -> usize { self.impl__0(v, rt::zeroed!(integer_sequence_usize_0)) }
}

impl fast_hash_tuple_u32 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_u32) -> usize { self.impl__0(v, rt::zeroed!(integer_sequence_usize_0)) }
}

impl fast_hash_e865 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_usize_NameRef_d430) -> usize {
        self.impl__0_1_2_3_4(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl fast_hash_tuple_usize {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_usize) -> usize { self.impl__0(v, rt::zeroed!(integer_sequence_usize_0)) }
}

impl fast_hash_tuple_u16_RegisterRepresentation {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_u16_RegisterRepresentation) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_SharedFlag_bool {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_SharedFlag_bool) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_LazyDeoptOnThrow {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_LazyDeoptOnThrow) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_da05 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Vector_Case_Block_ptr_BranchHint) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_tuple_AbortReason {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_AbortReason) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_0d24 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_AllocationType_c697) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_AtomicMemoryOrder) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_ConvertReceiverMode {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ConvertReceiverMode) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_CreateArgumentsType_i32 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_CreateArgumentsType_i32) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_ElementsKind {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ElementsKind) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_ExternalArrayType {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ExternalArrayType) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Handle_FeedbackCell) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_14a9 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Conversion_LazyDeoptOnThrow) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_RootIndex {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_RootIndex) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_ExternalPointerTagRange {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ExternalPointerTagRange) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_4835 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_28dc) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_tuple_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ZoneCompactSet_MapRef) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_CheckForNull_SharedFlag {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_CheckForNull_SharedFlag) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_ElementsTransition {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ElementsTransition) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_5644 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_0ef5) -> usize { self.impl__0(v, rt::zeroed!(integer_sequence_usize_0)) }
}

impl fast_hash_tuple_FeedbackSource {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_FeedbackSource) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_f8e5 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_71b1) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_3be7 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_NameRef_98d9) -> usize {
        self.impl__0_1_2_3_4(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl fast_hash_tuple_StackCheckKind {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_StackCheckKind) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_TrapId {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_TrapId) -> usize { self.impl__0(v, rt::zeroed!(integer_sequence_usize_0)) }
}

impl fast_hash_tuple_WasmTypeCheckConfig {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_WasmTypeCheckConfig) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_i32_0e6f7 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_i32_0c2ac) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_38d9 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_BinOp_b903) -> usize {
        self.impl__0_1_2_3_4_5(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
    }
}

impl fast_hash_a264 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_BinOp_5d39) -> usize {
        self.impl__0_1_2_3_4(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl fast_hash_4749 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_BinOp_ValueType_f902) -> usize {
        self.impl__0_1_2_3(v, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl turboshaft_fast_hash_tuple_Kind_i32_80a5d {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_i32_6d9b6) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_a1480 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_5f01f) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_d6422 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_e85de) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_8687b {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_f707a) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_Block_ptr_bool {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Block_ptr_bool) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_4b57 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Block_ptr_3aa7) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_f682 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Block_ptr_Block_ptr_BranchHint) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_b20f {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_Assumption_ca6c) -> usize {
        self.impl__0_1_2_3(v, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl fast_hash_96a7 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_587f) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_373b {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_RegisterRepresentation) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_b80c {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_UntaggedKind_InputAssumptions_b551d) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_5304 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_JSPrimitiveKind_FeedbackSource) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_771e {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_JSPrimitiveKind_240d) -> usize {
        self.impl__0_1_2_3(v, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl turboshaft_fast_hash_tuple_Kind_Kind_54a12 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_Kind_a4ecc) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_5183 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_JSPrimitiveKind_e58c) -> usize {
        self.impl__0_1_2_3(v, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl turboshaft_fast_hash_tuple_Kind_dfb9d {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_e7b43) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_38651 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_72346) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_FloatRepresentation_6e2c4 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_FloatRepresentation_ebc3b) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_FloatRepresentation_8ffc1 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_FloatRepresentation_810fe) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_f8a43 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_48505) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_78b4c {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_78fd2) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_7927d {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_10efb) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_49441 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_6c71e) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_48e5 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_TrustedPointerTagRange_i32) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_0dc9 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_2c52) -> usize {
        self.impl__0_1_2_3_4_5_6_7(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6_7))
    }
}

impl fast_hash_2d2a {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_d70f) -> usize {
        self.impl__0_1_2_3_4(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl turboshaft_fast_hash_tuple_Kind_Kind_a8e87 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_Kind_86261) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_TransformKind_i32_debe4 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_TransformKind_i32_586b8) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl turboshaft_fast_hash_tuple_Kind_TransformKind_i32_cb7b2 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_TransformKind_i32_b93b0) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_tuple_Kind_AllocationType {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_AllocationType) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_0fe0 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_NumericKind_FloatRepresentation) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_Kind_InputAssumptions {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_InputAssumptions) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_OpEffects_bool {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_OpEffects_bool) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_b99af {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_WordRepresentation_6e833) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_b53eb {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_WordRepresentation_2ae12) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_2cbe {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_01ab) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_de77 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_dd07) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_4fd5 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_fbcc) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_fa18 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_RegisterRepresentation_Type_bool) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_tuple_RegisterRepresentation {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_RegisterRepresentation) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_Mode {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Mode_45cdb) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_d832f {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_WordRepresentation_277d2) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_b2e9c {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_6873d) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_u8_bb4ba {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_u8_a0bba) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_Mode_Kind_LaneKind_u8_i32 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Mode_Kind_LaneKind_u8_i32) -> usize {
        self.impl__0_1_2_3_4(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl turboshaft_fast_hash_tuple_Kind_c38e3 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_563b9) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_Kind_u8_u8 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_u8_u8) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl turboshaft_fast_hash_tuple_Kind_u8_04aef {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_u8_c2944) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_4c87d {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_eac9e) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_Kind_array_u8_16 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_array_u8_16) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_b65f6 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_80777) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_941a8 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_ae85e) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_5ed6b {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_0c286) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_c337a {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_81e81) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_13bc1 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_22bbd) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_a5806 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_05e19) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_b4491 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_0e8ac) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_8dcfe {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_5b1bf) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_5bd43 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_1b4be) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_41bd8 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_33f18) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_fdf31 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_8a041) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_79dc9 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_c5b21) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_e4fd9 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_1692b) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_1899 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_b784) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl fast_hash_bf21 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_UntaggedKind_InputAssumptions_7214e) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_4991 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_3350) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(integer_sequence_usize_0_1_2))
    }
}

impl turboshaft_fast_hash_tuple_Kind_55e01 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_5a63d) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_0f605 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_4b1bd) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl turboshaft_fast_hash_tuple_Kind_55c01 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_f31ea) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_53fb {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_Kind_5b85) -> usize {
        self.impl__0_1_2_3(v, rt::zeroed!(integer_sequence_usize_0_1_2_3))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_065e1 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_WordRepresentation_a6ea7) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_b23c6 {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_tuple_Kind_WordRepresentation_0499e) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_NodeType {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_NodeType) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple_ModuleTypeIndex {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ModuleTypeIndex) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_97f0 {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ValueType_e5b7) -> usize {
        self.impl__0_1_2_3_4(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4))
    }
}

impl fast_hash_tuple_ValueType_TrapId {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ValueType_TrapId) -> usize {
        self.impl__0_1(v, rt::zeroed!(integer_sequence_usize_0_1))
    }
}

impl fast_hash_tuple_ValueType {
    #[inline]
    pub unsafe fn call(self, v: *const tuple_ValueType) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }
}

impl fast_hash_tuple {
    #[inline(always)]
    pub unsafe fn impl_(self, v: tuple, p2: integer_sequence_usize) -> usize { fast_hash_combine() }
}

impl fast_hash_tuple_bool_TrapId {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_bool_TrapId, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_bool_TrapId(*get_0_bool_TrapId(v), *get_1_bool_TrapId(v))
    }
}

impl fast_hash_tuple_bool {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_bool, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_bool(*get_0_bool_1094(v))
    }
}

impl fast_hash_tuple_const_i8_ptr {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_const_i8_ptr, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_const_i8_ptr(*get_0_const_i8_ptr_1094(v))
    }
}

impl fast_hash_0fed {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_const_DeoptimizeParameters_ptr, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_const_DeoptimizeParameters_ptr(*get_0_const_DeoptimizeParameters_ptr_1094(v))
    }
}

impl fast_hash_e317 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_919a, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_50fc(*get_0_44dc(v), *get_1_5f99(v), get_2_b143(v))
    }
}

impl fast_hash_b60f {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_0317, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_f8e1(*get_0_dc54(v), *get_1_db98(v))
    }
}

impl fast_hash_tuple_const_TSCallDescriptor_ptr {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_const_TSCallDescriptor_ptr, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_const_TSCallDescriptor_ptr(*get_0_const_TSCallDescriptor_ptr(v))
    }
}

impl fast_hash_3d43 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3(self, v: *const tuple_c060, p2: integer_sequence_usize_0_1_2_3) -> usize {
        fast_hash_combine_a3ad(*get_0_84ef(v), *get_1_9c24(v), get_2_2960(v), get_3_9c36(v))
    }
}

impl fast_hash_tuple_const_ArrayType_ptr {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_const_ArrayType_ptr, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_const_ArrayType_ptr(*get_0_const_ArrayType_ptr_1094(v))
    }
}

impl fast_hash_5bca {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_5(self, v: *const tuple_3f4e, p2: integer_sequence_usize_0_1_2_3_4_5) -> usize {
        fast_hash_combine_cb02(
            get_0_de85(v),
            get_1_f9fc(v),
            *get_2_c2a7(v),
            *get_3_88a2(v),
            *get_4_f5dd(v),
            get_5_0213(v),
        )
    }
}

impl fast_hash_e26a {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_5_6(self, v: *const tuple_a1a0, p2: integer_sequence_usize_0_1_2_3_4_5_6) -> usize {
        fast_hash_combine_bf26(
            get_0_6d15(v),
            get_1_702b(v),
            *get_2_95ed(v),
            *get_3_2ccd(v),
            get_4_cd13(v),
            *get_5_d9d6(v),
            *get_6_fc88(v),
        )
    }
}

impl fast_hash_b8d5 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_d707, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_7fcf(*get_0_ea36(v), *get_1_bbca(v))
    }
}

impl fast_hash_tuple_const_WasmGlobal_ptr {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_const_WasmGlobal_ptr, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_const_WasmGlobal_ptr(*get_0_const_WasmGlobal_ptr_1094(v))
    }
}

impl fast_hash_tuple_i32_i32_bool {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_i32_i32_bool, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_i32_i32_bool(
            get_0_i32_i32_bool_1094(v),
            *get_1_i32_i32_bool_1094(v),
            *get_2_i32_i32_bool_1094(v),
        )
    }
}

impl fast_hash_bda1 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_i32_5ef2, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_i32_5754(get_0_i32_b11c(v), get_1_i32_e4fa(v), *get_2_i32_746a(v))
    }
}

impl fast_hash_tuple_i32 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_i32, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_i32(*get_0_i32_1094(v))
    }
}

impl fast_hash_tuple_array_u8_16 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_array_u8_16, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_array_u8_16(get_0_array_u8_16_1094(v))
    }
}

impl fast_hash_tuple_array_u8_32 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_array_u8_32, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_array_u8_32(get_0_array_u8_32_1094(v))
    }
}

impl fast_hash_tuple_u8 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_u8, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_u8(*get_0_u8_1094(v))
    }
}

impl fast_hash_tuple_u32 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_u32, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_u32(*get_0_u32_1094(v))
    }
}

impl fast_hash_e865 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4(
        self,
        v: *const tuple_usize_NameRef_d430,
        p2: integer_sequence_usize_0_1_2_3_4,
    ) -> usize {
        fast_hash_combine_usize_NameRef_b85b(
            get_0_usize_NameRef_6f16(v),
            get_1_usize_NameRef_da92(v),
            get_2_usize_NameRef_0a77(v),
            *get_3_usize_NameRef_95e8(v),
            get_4_usize_NameRef_298c(v),
        )
    }
}

impl fast_hash_tuple_usize {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_usize, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_usize(*get_0_usize_1094(v))
    }
}

impl fast_hash_tuple_u16_RegisterRepresentation {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_u16_RegisterRepresentation, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_u16_RegisterRepresentation(
            *get_0_u16_RegisterRepresentation_1094(v),
            *get_1_u16_RegisterRepresentation_1094(v),
        )
    }
}

impl fast_hash_tuple_SharedFlag_bool {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_SharedFlag_bool, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_SharedFlag_bool(get_0_SharedFlag_bool_1094(v), *get_1_SharedFlag_bool_1094(v))
    }
}

impl fast_hash_tuple_LazyDeoptOnThrow {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_LazyDeoptOnThrow, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_LazyDeoptOnThrow(get_0_LazyDeoptOnThrow_1094(v))
    }
}

impl fast_hash_da05 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(
        self,
        v: *const tuple_Vector_Case_Block_ptr_BranchHint,
        p2: integer_sequence_usize_0_1_2,
    ) -> usize {
        fast_hash_combine_Vector_Case_Block_ptr_BranchHint(
            get_0_Vector_Case_7d0f(v),
            *get_1_Vector_Case_e207(v),
            *get_2_Vector_Case_6247(v),
        )
    }
}

impl fast_hash_tuple_AbortReason {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_AbortReason, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_AbortReason(*get_0_AbortReason_1094(v))
    }
}

impl fast_hash_0d24 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_AllocationType_c697, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_AllocationType_f745(*get_0_AllocationType_3bb9(v), *get_1_AllocationType_5131(v))
    }
}

impl fast_hash_tuple_AtomicMemoryOrder {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_AtomicMemoryOrder, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_AtomicMemoryOrder(*get_0_AtomicMemoryOrder_1094(v))
    }
}

impl fast_hash_tuple_ConvertReceiverMode {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ConvertReceiverMode, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ConvertReceiverMode(*get_0_ConvertReceiverMode_1094(v))
    }
}

impl fast_hash_tuple_CreateArgumentsType_i32 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_CreateArgumentsType_i32, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_CreateArgumentsType_i32(
            get_0_CreateArgumentsType_i32_1094(v),
            *get_1_CreateArgumentsType_i32_1094(v),
        )
    }
}

impl fast_hash_tuple_ElementsKind {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ElementsKind, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ElementsKind(*get_0_ElementsKind_1094(v))
    }
}

impl fast_hash_tuple_ExternalArrayType {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ExternalArrayType, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ExternalArrayType(*get_0_ExternalArrayType_1094(v))
    }
}

impl fast_hash_tuple_Handle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_Handle_FeedbackCell, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_Handle_FeedbackCell(*get_0_Handle_FeedbackCell_1094(v))
    }
}

impl fast_hash_14a9 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const tuple_Conversion_LazyDeoptOnThrow,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        fast_hash_combine_Conversion_LazyDeoptOnThrow(
            *get_0_Conversion_LazyDeoptOnThrow_1094(v),
            get_1_Conversion_LazyDeoptOnThrow_1094(v),
        )
    }
}

impl fast_hash_tuple_RootIndex {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_RootIndex, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_RootIndex(*get_0_RootIndex_1094(v))
    }
}

impl fast_hash_tuple_ExternalPointerTagRange {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ExternalPointerTagRange, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ExternalPointerTagRange(*get_0_ExternalPointerTagRange_1094(v))
    }
}

impl fast_hash_4835 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_28dc, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_38ec(get_0_326d(v), get_1_cffb(v), get_2_3636(v))
    }
}

impl fast_hash_tuple_ZoneCompactSet_MapRef {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ZoneCompactSet_MapRef, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ZoneCompactSet_MapRef(*get_0_ZoneCompactSet_MapRef_1094(v))
    }
}

impl fast_hash_tuple_CheckForNull_SharedFlag {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_CheckForNull_SharedFlag, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_CheckForNull_SharedFlag(*get_0_CheckForNull_SharedFlag(v), get_1_CheckForNull_SharedFlag(v))
    }
}

impl fast_hash_tuple_ElementsTransition {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ElementsTransition, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ElementsTransition(get_0_ElementsTransition_1094(v))
    }
}

impl fast_hash_5644 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_0ef5, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_88ea(get_0_b0df(v))
    }
}

impl fast_hash_tuple_FeedbackSource {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_FeedbackSource, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_FeedbackSource(get_0_FeedbackSource_1094(v))
    }
}

impl fast_hash_f8e5 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_71b1, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_9116(get_0_07b0(v), get_1_1a04(v))
    }
}

impl fast_hash_3be7 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4(self, v: *const tuple_NameRef_98d9, p2: integer_sequence_usize_0_1_2_3_4) -> usize {
        fast_hash_combine_NameRef_c876(
            get_0_NameRef_d128(v),
            get_1_NameRef_8a72(v),
            get_2_NameRef_e327(v),
            get_3_NameRef_a056(v),
            get_4_NameRef_211a(v),
        )
    }
}

impl fast_hash_tuple_StackCheckKind {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_StackCheckKind, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_StackCheckKind(*get_0_StackCheckKind_1094(v))
    }
}

impl fast_hash_tuple_TrapId {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_TrapId, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_TrapId(*get_0_TrapId(v))
    }
}

impl fast_hash_tuple_WasmTypeCheckConfig {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_WasmTypeCheckConfig, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_WasmTypeCheckConfig(get_0_WasmTypeCheckConfig(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_i32_0e6f7 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const __Cr_tuple_Kind_i32_0c2ac, p2: integer_sequence_usize_0_1) -> usize {
        turboshaft_fast_hash_combine_Kind_i32_Kind_ref_i32_ref_71_fd9ed(
            __Cr_get_0_Kind_i32_tuple_Kind_i32_ref_1094_78b0e(v),
            *__Cr_get_1_Kind_i32_tuple_Kind_i32_ref_1094_02c1c(v),
        )
    }
}

impl fast_hash_38d9 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_5(self, v: *const tuple_BinOp_b903, p2: integer_sequence_usize_0_1_2_3_4_5) -> usize {
        fast_hash_combine_BinOp_f331(
            get_0_BinOp_09d5(v),
            get_1_BinOp_8d76(v),
            get_2_BinOp_17c1(v),
            *get_3_BinOp_396f(v),
            *get_4_BinOp_5d70(v),
            *get_5_BinOp_2904(v),
        )
    }
}

impl fast_hash_a264 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4(self, v: *const tuple_BinOp_5d39, p2: integer_sequence_usize_0_1_2_3_4) -> usize {
        fast_hash_combine_BinOp_6478(
            *get_0_BinOp_df3b(v),
            *get_1_BinOp_c06d(v),
            *get_2_BinOp_be68(v),
            *get_3_BinOp_2b1d(v),
            *get_4_BinOp_ab34(v),
        )
    }
}

impl fast_hash_4749 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3(
        self,
        v: *const tuple_BinOp_ValueType_f902,
        p2: integer_sequence_usize_0_1_2_3,
    ) -> usize {
        fast_hash_combine_BinOp_ValueType_982c(
            *get_0_BinOp_9090(v),
            *get_1_BinOp_c2c1(v),
            get_2_BinOp_8cd7(v),
            *get_3_BinOp_f278(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_i32_80a5d {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const __Cr_tuple_Kind_i32_6d9b6, p2: integer_sequence_usize_0_1) -> usize {
        turboshaft_fast_hash_combine_Kind_i32_Kind_ref_i32_ref_71_3bae2(
            __Cr_get_0_Kind_i32_tuple_Kind_i32_ref_1094_7a9e5(v),
            *__Cr_get_1_Kind_i32_tuple_Kind_i32_ref_1094_5da58(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_a1480 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_5f01f, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_ad90b(*__Cr_get_0_Kind_tuple_Kind_ref_1094_87424(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_d6422 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_e85de, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_5d7f2(*__Cr_get_0_Kind_tuple_Kind_ref_1094_31faa(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_8687b {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_f707a, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_a6d4d(*__Cr_get_0_Kind_tuple_Kind_ref_1094_06514(v))
    }
}

impl fast_hash_tuple_Block_ptr_bool {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_Block_ptr_bool, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_Block_ptr_bool(*get_0_Block_ptr_bool_1094(v), *get_1_Block_ptr_bool_1094(v))
    }
}

impl fast_hash_4b57 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_Block_ptr_3aa7, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_Block_ptr_96e1(get_0_Block_ptr_2738(v), get_1_Block_ptr_93c3(v), *get_2_Block_ptr_5076(v))
    }
}

impl fast_hash_f682 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(
        self,
        v: *const tuple_Block_ptr_Block_ptr_BranchHint,
        p2: integer_sequence_usize_0_1_2,
    ) -> usize {
        fast_hash_combine_Block_ptr_Block_ptr_BranchHint(
            get_0_Block_ptr_Block_ptr_BranchHint_1094(v),
            *get_1_Block_ptr_Block_ptr_BranchHint_1094(v),
            *get_2_Block_ptr_Block_ptr_BranchHint_1094(v),
        )
    }
}

impl fast_hash_b20f {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3(
        self,
        v: *const tuple_Kind_Assumption_ca6c,
        p2: integer_sequence_usize_0_1_2_3,
    ) -> usize {
        fast_hash_combine_Kind_Assumption_4877(
            *get_0_Kind_c91d(v),
            *get_1_Kind_cace(v),
            *get_2_Kind_cc4b(v),
            *get_3_Kind_7f01(v),
        )
    }
}

impl fast_hash_96a7 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_Kind_587f, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_Kind_dc38(get_0_Kind_71c8(v), get_1_Kind_8c7b(v), get_2_Kind_e693(v))
    }
}

impl fast_hash_373b {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const tuple_Kind_RegisterRepresentation,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        fast_hash_combine_Kind_RegisterRepresentation(
            *get_0_Kind_RegisterRepresentation_1094(v),
            *get_1_Kind_RegisterRepresentation_1094(v),
        )
    }
}

impl fast_hash_b80c {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_UntaggedKind_InputAssumptions_b551d,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_UntaggedKind_InputAssumptions_UntaggedKind_ref_InputAssumptions_ref_71_65594(
            *__Cr_get_0_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_52a44(v),
            *__Cr_get_1_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_5c8c7(v),
        )
    }
}

impl fast_hash_5304 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const tuple_JSPrimitiveKind_FeedbackSource,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        fast_hash_combine_JSPrimitiveKind_FeedbackSource(
            get_0_JSPrimitiveKind_FeedbackSource_1094(v),
            get_1_JSPrimitiveKind_FeedbackSource_1094(v),
        )
    }
}

impl fast_hash_771e {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3(
        self,
        v: *const tuple_JSPrimitiveKind_240d,
        p2: integer_sequence_usize_0_1_2_3,
    ) -> usize {
        fast_hash_combine_JSPrimitiveKind_0076(get_0_c727(v), get_1_8fe3(v), get_2_d7e5(v), get_3_3592(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_Kind_54a12 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const __Cr_tuple_Kind_Kind_a4ecc, p2: integer_sequence_usize_0_1) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_Kind_ref_Kind_ref_71_06002(
            *__Cr_get_0_Kind_Kind_tuple_Kind_Kind_ref_1094_418ed(v),
            *__Cr_get_1_Kind_Kind_tuple_Kind_Kind_ref_1094_21b0c(v),
        )
    }
}

impl fast_hash_5183 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3(
        self,
        v: *const tuple_JSPrimitiveKind_e58c,
        p2: integer_sequence_usize_0_1_2_3,
    ) -> usize {
        fast_hash_combine_JSPrimitiveKind_c0fa(*get_0_6bef(v), *get_1_262f(v), *get_2_4ba6(v), *get_3_bb41(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_dfb9d {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_e7b43, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_ae922(*__Cr_get_0_Kind_tuple_Kind_ref_1094_ea3cf(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_38651 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_72346, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_8a4cd(*__Cr_get_0_Kind_tuple_Kind_ref_1094_b50fb(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_FloatRepresentation_6e2c4 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_FloatRepresentation_ebc3b,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_FloatRepresentation_Kind_ref_FloatRepresentation_ref_71_31cc3(
            *__Cr_get_0_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_7fcfd(v),
            *__Cr_get_1_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_1d86d(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_FloatRepresentation_8ffc1 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_FloatRepresentation_810fe,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_FloatRepresentation_Kind_ref_FloatRepresentation_ref_71_710c8(
            *__Cr_get_0_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_cab17(v),
            *__Cr_get_1_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_1094_8d733(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_f8a43 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_48505, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_e7c9d(*__Cr_get_0_Kind_tuple_Kind_ref_1094_69b40(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_78b4c {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_78fd2,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_LazyDeoptOnThrow_Kind_ref_LazyDeoptOnThrow_ref_71_0399b(
            *__Cr_get_0_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_ac967(v),
            __Cr_get_1_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_e1990(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_7927d {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_10efb,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_LazyDeoptOnThrow_Kind_ref_LazyDeoptOnThrow_ref_71_78abe(
            *__Cr_get_0_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_593e5(v),
            __Cr_get_1_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_355bf(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_49441 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_6c71e, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_90d2b(*__Cr_get_0_Kind_tuple_Kind_ref_1094_3c689(v))
    }
}

impl fast_hash_48e5 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(
        self,
        v: *const tuple_Kind_TrustedPointerTagRange_i32,
        p2: integer_sequence_usize_0_1_2,
    ) -> usize {
        fast_hash_combine_Kind_TrustedPointerTagRange_i32(get_0_Kind_e405(v), get_1_Kind_f3e3(v), *get_2_Kind_4d93(v))
    }
}

impl fast_hash_0dc9 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_5_6_7(
        self,
        v: *const tuple_Kind_2c52,
        p2: integer_sequence_usize_0_1_2_3_4_5_6_7,
    ) -> usize {
        fast_hash_combine_Kind_5d75(
            get_0_Kind_ae92(v),
            get_1_Kind_a792(v),
            get_2_Kind_b5cd(v),
            get_3_Kind_6c9b(v),
            *get_4_Kind_efd2(v),
            *get_5_Kind_0f77(v),
            *get_6_Kind_b8a2(v),
            *get_7_Kind_d8fe(v),
        )
    }
}

impl fast_hash_2d2a {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4(self, v: *const tuple_Kind_d70f, p2: integer_sequence_usize_0_1_2_3_4) -> usize {
        fast_hash_combine_Kind_3b93(
            get_0_Kind_361a(v),
            get_1_Kind_8518(v),
            get_2_Kind_4e05(v),
            *get_3_Kind_3fee(v),
            *get_4_Kind_732c(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_Kind_a8e87 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const __Cr_tuple_Kind_Kind_86261, p2: integer_sequence_usize_0_1) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_Kind_ref_Kind_ref_71_f8b85(
            *__Cr_get_0_Kind_Kind_tuple_Kind_Kind_ref_1094_e8600(v),
            *__Cr_get_1_Kind_Kind_tuple_Kind_Kind_ref_1094_7311a(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_TransformKind_i32_debe4 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(
        self,
        v: *const __Cr_tuple_Kind_TransformKind_i32_586b8,
        p2: integer_sequence_usize_0_1_2,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_TransformKind_i32_Kind_ref_TransformKind_ref_i32_ref_71_f07ef(
            __Cr_get_0_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_e2ef4(v),
            __Cr_get_1_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_c9dbe(v),
            *__Cr_get_2_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_0a021(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_TransformKind_i32_cb7b2 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(
        self,
        v: *const __Cr_tuple_Kind_TransformKind_i32_b93b0,
        p2: integer_sequence_usize_0_1_2,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_TransformKind_i32_Kind_ref_TransformKind_ref_i32_ref_71_97680(
            __Cr_get_0_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_14d78(v),
            __Cr_get_1_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_268e2(v),
            *__Cr_get_2_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_1094_5bdeb(v),
        )
    }
}

impl fast_hash_tuple_Kind_AllocationType {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_Kind_AllocationType, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_Kind_AllocationType(*get_0_Kind_AllocationType_1094(v), *get_1_Kind_AllocationType_1094(v))
    }
}

impl fast_hash_0fe0 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const tuple_NumericKind_FloatRepresentation,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        fast_hash_combine_NumericKind_FloatRepresentation(*get_0_NumericKind_d096(v), *get_1_NumericKind_3fa5(v))
    }
}

impl fast_hash_tuple_Kind_InputAssumptions {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_Kind_InputAssumptions, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_Kind_InputAssumptions(
            *get_0_Kind_InputAssumptions_1094(v),
            *get_1_Kind_InputAssumptions_1094(v),
        )
    }
}

impl fast_hash_tuple_OpEffects_bool {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_OpEffects_bool, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_OpEffects_bool(*get_0_OpEffects_bool(v), *get_1_OpEffects_bool(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_b99af {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_WordRepresentation_6e833,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_0fa20(
            *__Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_7ef9f(v),
            *__Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_f10b9(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_b53eb {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_WordRepresentation_2ae12,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_507c4(
            *__Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_d0fbe(v),
            *__Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_c570b(v),
        )
    }
}

impl fast_hash_2cbe {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_01ab, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_248b(*get_0_466e(v), *get_1_b558(v), *get_2_9324(v))
    }
}

impl fast_hash_de77 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_dd07, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_b665(get_0_b177(v), get_1_08fb(v), get_2_20fd(v))
    }
}

impl fast_hash_4fd5 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_fbcc, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_ac73(*get_0_6155(v), *get_1_e0cd(v), *get_2_3828(v))
    }
}

impl fast_hash_fa18 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(
        self,
        v: *const tuple_RegisterRepresentation_Type_bool,
        p2: integer_sequence_usize_0_1_2,
    ) -> usize {
        fast_hash_combine_RegisterRepresentation_Type_bool(*get_0_6fcf(v), get_1_8777(v), *get_2_3ebe(v))
    }
}

impl fast_hash_tuple_RegisterRepresentation {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_RegisterRepresentation, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_RegisterRepresentation(*get_0_RegisterRepresentation_1094(v))
    }
}

impl fast_hash_tuple_Mode {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Mode_45cdb, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_Mode(*__Cr_get_0_Mode_tuple_Mode_ref_1094_19599(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_d832f {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_WordRepresentation_277d2,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_95199(
            *__Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_f38ca(v),
            *__Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_5f4f8(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_b2e9c {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_6873d, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_cb22b(*__Cr_get_0_Kind_tuple_Kind_ref_1094_9efbb(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_u8_bb4ba {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const __Cr_tuple_Kind_u8_a0bba, p2: integer_sequence_usize_0_1) -> usize {
        turboshaft_fast_hash_combine_Kind_u8_Kind_ref_u8_ref_71_fc0d8(
            *__Cr_get_0_Kind_u8_tuple_Kind_u8_ref_1094_77df7(v),
            *__Cr_get_1_Kind_u8_tuple_Kind_u8_ref_1094_8c75e(v),
        )
    }
}

impl fast_hash_tuple_Mode_Kind_LaneKind_u8_i32 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4(
        self,
        v: *const tuple_Mode_Kind_LaneKind_u8_i32,
        p2: integer_sequence_usize_0_1_2_3_4,
    ) -> usize {
        fast_hash_combine_Mode_Kind_LaneKind_u8_i32(
            get_0_Mode_Kind_LaneKind_u8_i32_1094(v),
            get_1_Mode_Kind_LaneKind_u8_i32_1094(v),
            get_2_Mode_Kind_LaneKind_u8_i32_1094(v),
            get_3_Mode_Kind_LaneKind_u8_i32_1094(v),
            *get_4_Mode_Kind_LaneKind_u8_i32_1094(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_c38e3 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_563b9, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_e9722(*__Cr_get_0_Kind_tuple_Kind_ref_1094_9319f(v))
    }
}

impl fast_hash_tuple_Kind_u8_u8 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_Kind_u8_u8, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_Kind_u8_u8(*get_0_Kind_u8_u8_1094(v), *get_1_Kind_u8_u8_1094(v), *get_2_Kind_u8_u8_1094(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_u8_04aef {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const __Cr_tuple_Kind_u8_c2944, p2: integer_sequence_usize_0_1) -> usize {
        turboshaft_fast_hash_combine_Kind_u8_Kind_ref_u8_ref_71_936c8(
            *__Cr_get_0_Kind_u8_tuple_Kind_u8_ref_1094_d7ee6(v),
            *__Cr_get_1_Kind_u8_tuple_Kind_u8_ref_1094_21cc3(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_4c87d {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_eac9e, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_7739f(*__Cr_get_0_Kind_tuple_Kind_ref_1094_60fe5(v))
    }
}

impl fast_hash_tuple_Kind_array_u8_16 {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_Kind_array_u8_16, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_Kind_array_u8_16(get_0_Kind_array_u8_16_1094(v), get_1_Kind_array_u8_16_1094(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_b65f6 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_80777, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_0c4ef(*__Cr_get_0_Kind_tuple_Kind_ref_1094_26e31(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_941a8 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_ae85e, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_4bcc5(*__Cr_get_0_Kind_tuple_Kind_ref_1094_e7230(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_5ed6b {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_0c286, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_d6e11(*__Cr_get_0_Kind_tuple_Kind_ref_1094_918ce(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_c337a {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_81e81, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_d06af(*__Cr_get_0_Kind_tuple_Kind_ref_1094_b0f1f(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_13bc1 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_22bbd, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_eac90(*__Cr_get_0_Kind_tuple_Kind_ref_1094_4593d(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_a5806 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_05e19, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_fae81(*__Cr_get_0_Kind_tuple_Kind_ref_1094_2eebe(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_b4491 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_0e8ac, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_aa605(*__Cr_get_0_Kind_tuple_Kind_ref_1094_f7ef8(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_8dcfe {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_5b1bf, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_b39f7(*__Cr_get_0_Kind_tuple_Kind_ref_1094_7822b(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_5bd43 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_1b4be, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_aa47e(*__Cr_get_0_Kind_tuple_Kind_ref_1094_3f628(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_41bd8 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_33f18, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_a1c77(*__Cr_get_0_Kind_tuple_Kind_ref_1094_96072(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_fdf31 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_8a041, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_296dc(*__Cr_get_0_Kind_tuple_Kind_ref_1094_122f6(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_79dc9 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_c5b21, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_e0f1d(*__Cr_get_0_Kind_tuple_Kind_ref_1094_0f8a0(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_e4fd9 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_1692b,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_LazyDeoptOnThrow_Kind_ref_LazyDeoptOnThrow_ref_71_ceb87(
            *__Cr_get_0_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_28fd1(v),
            __Cr_get_1_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_1094_29fb6(v),
        )
    }
}

impl fast_hash_1899 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_Kind_b784, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_Kind_5492(get_0_Kind_835b(v), get_1_Kind_9d93(v), *get_2_Kind_7823(v))
    }
}

impl fast_hash_bf21 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_UntaggedKind_InputAssumptions_7214e,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_UntaggedKind_InputAssumptions_UntaggedKind_ref_InputAssumptions_ref_71_c6fda(
            *__Cr_get_0_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_30d50(v),
            *__Cr_get_1_UntaggedKind_InputAssumptions_tuple_UntaggedKind_InputAssumptions_ref_1094_5a527(v),
        )
    }
}

impl fast_hash_4991 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_Kind_3350, p2: integer_sequence_usize_0_1_2) -> usize {
        fast_hash_combine_Kind_681c(*get_0_Kind_e9a5(v), *get_1_Kind_cad4(v), *get_2_Kind_c932(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_55e01 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_5a63d, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_5246d(*__Cr_get_0_Kind_tuple_Kind_ref_1094_a3c94(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_0f605 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_4b1bd, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_499a1(*__Cr_get_0_Kind_tuple_Kind_ref_1094_f92e0(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_55c01 {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_Kind_f31ea, p2: integer_sequence_usize_0) -> usize {
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_b7f29(*__Cr_get_0_Kind_tuple_Kind_ref_1094_4bb8d(v))
    }
}

impl fast_hash_53fb {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3(self, v: *const tuple_Kind_5b85, p2: integer_sequence_usize_0_1_2_3) -> usize {
        fast_hash_combine_Kind_c5ef(get_0_Kind_0fec(v), get_1_Kind_19db(v), get_2_Kind_26ce(v), *get_3_Kind_1bcf(v))
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_065e1 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_WordRepresentation_a6ea7,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_a64f3(
            *__Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_baa5e(v),
            *__Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_18900(v),
        )
    }
}

impl turboshaft_fast_hash_tuple_Kind_WordRepresentation_b23c6 {
    #[inline(always)]
    pub unsafe fn impl__0_1(
        self,
        v: *const __Cr_tuple_Kind_WordRepresentation_0499e,
        p2: integer_sequence_usize_0_1,
    ) -> usize {
        turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_7994a(
            *__Cr_get_0_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_63660(v),
            *__Cr_get_1_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_1094_1fd70(v),
        )
    }
}

impl fast_hash_tuple_NodeType {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_NodeType, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_NodeType(*get_0_NodeType_1094(v))
    }
}

impl fast_hash_tuple_ModuleTypeIndex {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ModuleTypeIndex, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ModuleTypeIndex(*get_0_ModuleTypeIndex_1094(v))
    }
}

impl fast_hash_97f0 {
    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4(self, v: *const tuple_ValueType_e5b7, p2: integer_sequence_usize_0_1_2_3_4) -> usize {
        fast_hash_combine_ValueType_b9c8(
            *get_0_ValueType_e6aa(v),
            get_1_ValueType_2306(v),
            get_2_ValueType_576a(v),
            *get_3_ValueType_351d(v),
            *get_4_ValueType_114d(v),
        )
    }
}

impl fast_hash_tuple_ValueType_TrapId {
    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_ValueType_TrapId, p2: integer_sequence_usize_0_1) -> usize {
        fast_hash_combine_ValueType_TrapId(*get_0_ValueType_TrapId(v), *get_1_ValueType_TrapId(v))
    }
}

impl fast_hash_tuple_ValueType {
    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const tuple_ValueType, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_ValueType(*get_0_ValueType_1094(v))
    }
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_737c(
    v: bool,
    vs: *const optional_AtomicMemoryOrder,
    vs_3: *const SharedFlag,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_023d(vs, vs_3), rt::zeroed!(fast_hash_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_LazyDeoptOnThrow(v: bool, vs: *const LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_LazyDeoptOnThrow(vs), rt::zeroed!(fast_hash_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_BytecodeOffset(v: *const bool, vs: BytecodeOffset) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_BytecodeOffset(vs), rt::zeroed!(fast_hash_bool).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_TrustedPointerTag(v: bool, vs: TrustedPointerTag) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_TrustedPointerTag(vs), rt::zeroed!(fast_hash_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_7433(v: bool, vs: CheckForNull, vs_3: *const optional_AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_CheckForNull_6837(vs, vs_3), rt::zeroed!(fast_hash_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_FeedbackSource(v: *const bool, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_FeedbackSource(vs), rt::zeroed!(fast_hash_bool).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_TrapId(v: bool, vs: TrapId) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_TrapId(vs), rt::zeroed!(fast_hash_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool(v: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_const_i8_ptr(v: *const i8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_const_i8_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_const_DeoptimizeParameters_ptr(v: *const DeoptimizeParameters) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_const_DeoptimizeParameters_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_50fc(
    v: *const FastApiCallParameters,
    vs: RegisterRepresentation,
    vs_3: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_0caa(vs, vs_3),
        rt::zeroed!(fast_hash_const_FastApiCallParameters_ptr).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f8e1(v: *const TSCallDescriptor, vs: OpEffects) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_OpEffects(vs),
        rt::zeroed!(fast_hash_const_TSCallDescriptor_ptr).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_const_TSCallDescriptor_ptr(v: *const TSCallDescriptor) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_const_TSCallDescriptor_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a3ad(
    v: *const ArrayType,
    vs: bool,
    vs_3: *const optional_AtomicMemoryOrder,
    vs_4: *const SharedFlag,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_bool_737c(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_const_ArrayType_ptr).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_const_ArrayType_ptr(v: *const ArrayType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_const_ArrayType_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_cb02(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: bool,
    vs_5: CheckForNull,
    vs_6: *const optional_AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_ModuleTypeIndex_5b9a(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash_const_StructType_ptr).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bf26(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: CheckForNull,
    vs_5: *const optional_AtomicMemoryOrder,
    vs_6: WriteBarrierKind,
    vs_7: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_ModuleTypeIndex_c568(vs, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash_const_StructType_ptr).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_e272(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: CheckForNull,
    vs_5: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_ModuleTypeIndex_086d(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_const_StructType_ptr).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7fcf(v: *const StructType, vs: ModuleTypeIndex) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_ModuleTypeIndex(vs),
        rt::zeroed!(fast_hash_const_StructType_ptr).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_const_WasmGlobal_ptr(v: *const WasmGlobal) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_const_WasmGlobal_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_bool_9975(
    v: i32,
    vs: bool,
    vs_3: CheckForNull,
    vs_4: *const optional_AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool_7433(vs, vs_3, vs_4), rt::zeroed!(fast_hash_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_bool_FeedbackSource(
    v: *const i32,
    vs: *const bool,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool_FeedbackSource(vs, vs_3), rt::zeroed!(fast_hash_i32).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_bool(v: i32, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_i32_bool(v: *const i32, vs: i32, vs_3: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_i32_bool(vs, vs_3), rt::zeroed!(fast_hash_i32).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_u8_bool_TrustedPointerTag(
    v: i32,
    vs: u8,
    vs_3: bool,
    vs_4: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_u8_bool_TrustedPointerTag(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_i32).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_u8(v: i32, vs: u8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u8(vs), rt::zeroed!(fast_hash_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_usize(v: i32, vs: usize) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_usize(vs), rt::zeroed!(fast_hash_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_CheckForNull_7ab3(
    v: i32,
    vs: CheckForNull,
    vs_3: *const optional_AtomicMemoryOrder,
    vs_4: WriteBarrierKind,
    vs_5: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_CheckForNull_30c6(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_i32).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_CheckForNull_e7c1(v: i32, vs: CheckForNull, vs_3: AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_CheckForNull_AtomicMemoryOrder(vs, vs_3),
        rt::zeroed!(fast_hash_i32).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_Block_ptr(v: *const i32, vs: *mut Block) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_Block_ptr(vs), rt::zeroed!(fast_hash_i32).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_BlockIndex_BranchHint(v: i32, vs: BlockIndex, vs_3: BranchHint) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_BlockIndex_BranchHint(vs, vs_3), rt::zeroed!(fast_hash_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_5754(v: *const i32, vs: *const RegisterRepresentation, vs_3: *const i8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_5297(vs, vs_3), rt::zeroed!(fast_hash_i32).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_ModuleTypeIndex_u8_bool(
    v: i32,
    vs: ModuleTypeIndex,
    vs_3: u8,
    vs_4: bool,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_ModuleTypeIndex_u8_bool(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_i32).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32(v: i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_array_u8_16(v: *const array_u8_16) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_array_u8_16).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_array_u8_32(v: *const array_u8_32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_array_u8_32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d216(
    v: *const optional_AtomicMemoryOrder,
    vs: i32,
    vs_3: u8,
    vs_4: bool,
    vs_5: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_u8_bool_TrustedPointerTag(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_023d(v: *const optional_AtomicMemoryOrder, vs: *const SharedFlag) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_SharedFlag(vs),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_967e(
    v: *const optional_AtomicMemoryOrder,
    vs: WriteBarrierKind,
    vs_3: ArraySetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_WriteBarrierKind_Kind_WriteBarrierKind_ref_Kind_ref_71_dbe9a(vs, vs_3),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_1f55(
    v: *const optional_AtomicMemoryOrder,
    vs: WriteBarrierKind,
    vs_3: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_WriteBarrierKind_Kind_WriteBarrierKind_ref_Kind_ref_71_d5376(vs, vs_3),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_optional_AtomicMemoryOrder(v: *const optional_AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple(v: tuple) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_bool_TrapId(v: *const tuple_bool_TrapId) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_bool_TrapId).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_bool(v: *const tuple_bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_const_i8_ptr(v: *const tuple_const_i8_ptr) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_const_i8_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6e89(v: *const tuple_const_DeoptimizeParameters_ptr) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_0fed).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0d75(v: *const tuple_919a) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_e317).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_18f6(v: *const tuple_0317) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_b60f).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_const_TSCallDescriptor_ptr(v: *const tuple_const_TSCallDescriptor_ptr) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_const_TSCallDescriptor_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_17b5(v: *const tuple_c060) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_3d43).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_const_ArrayType_ptr(v: *const tuple_const_ArrayType_ptr) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_const_ArrayType_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b29f(v: *const tuple_3f4e) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_5bca).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2a53(v: *const tuple_a1a0) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_e26a).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ec0d(v: *const tuple_d707) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_b8d5).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_const_WasmGlobal_ptr(v: *const tuple_const_WasmGlobal_ptr) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_const_WasmGlobal_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_i32_i32_bool(v: *const tuple_i32_i32_bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_i32_i32_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aadd(v: *const tuple_i32_5ef2) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_bda1).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_i32(v: *const tuple_i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_array_u8_16(v: *const tuple_array_u8_16) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_array_u8_16).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_array_u8_32(v: *const tuple_array_u8_32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_array_u8_32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_u8(v: *const tuple_u8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_u8).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_u32(v: *const tuple_u32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_u32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c7be(v: *const tuple_usize_NameRef_d430) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_e865).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_usize(v: *const tuple_usize) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_usize).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_u16_RegisterRepresentation(v: *const tuple_u16_RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_u16_RegisterRepresentation).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_SharedFlag_bool(v: *const tuple_SharedFlag_bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_SharedFlag_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_LazyDeoptOnThrow(v: *const tuple_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_LazyDeoptOnThrow).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6c1c(v: *const tuple_Vector_Case_Block_ptr_BranchHint) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_da05).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_AbortReason(v: *const tuple_AbortReason) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_AbortReason).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5ba0(v: *const tuple_AllocationType_c697) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_0d24).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_AtomicMemoryOrder(v: *const tuple_AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_AtomicMemoryOrder).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ConvertReceiverMode(v: *const tuple_ConvertReceiverMode) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ConvertReceiverMode).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_CreateArgumentsType_i32(v: *const tuple_CreateArgumentsType_i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_CreateArgumentsType_i32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ElementsKind(v: *const tuple_ElementsKind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ElementsKind).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ExternalArrayType(v: *const tuple_ExternalArrayType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ExternalArrayType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Handle_FeedbackCell(v: *const tuple_Handle_FeedbackCell) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Handle_FeedbackCell).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ff8d(v: *const tuple_Conversion_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_14a9).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_RootIndex(v: *const tuple_RootIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_RootIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ExternalPointerTagRange(v: *const tuple_ExternalPointerTagRange) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ExternalPointerTagRange).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f82e(v: *const tuple_28dc) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_4835).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ZoneCompactSet_MapRef(v: *const tuple_ZoneCompactSet_MapRef) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ZoneCompactSet_MapRef).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_CheckForNull_SharedFlag(v: *const tuple_CheckForNull_SharedFlag) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_CheckForNull_SharedFlag).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ElementsTransition(v: *const tuple_ElementsTransition) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ElementsTransition).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_80bf(v: *const tuple_0ef5) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_5644).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_FeedbackSource(v: *const tuple_FeedbackSource) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_FeedbackSource).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8d40(v: *const tuple_71b1) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_f8e5).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_adb7(v: *const tuple_NameRef_98d9) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_3be7).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_StackCheckKind(v: *const tuple_StackCheckKind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_StackCheckKind).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_TrapId(v: *const tuple_TrapId) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_TrapId).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_WasmTypeCheckConfig(v: *const tuple_WasmTypeCheckConfig) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_WasmTypeCheckConfig).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_i32_tuple_Kind_i32_ref_71_cc1a6(
    v: *const __Cr_tuple_Kind_i32_0c2ac,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_i32_0e6f7).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0ca3(v: *const tuple_BinOp_b903) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_38d9).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_80b6(v: *const tuple_BinOp_5d39) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_a264).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_007b(v: *const tuple_BinOp_ValueType_f902) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_4749).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_i32_tuple_Kind_i32_ref_71_1dd59(
    v: *const __Cr_tuple_Kind_i32_6d9b6,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_i32_80a5d).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_6111e(
    v: *const __Cr_tuple_Kind_5f01f,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_a1480).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_43c1d(
    v: *const __Cr_tuple_Kind_e85de,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_d6422).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_c57a0(
    v: *const __Cr_tuple_Kind_f707a,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_8687b).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Block_ptr_bool(v: *const tuple_Block_ptr_bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Block_ptr_bool).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b9a5(v: *const tuple_Block_ptr_3aa7) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_4b57).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_45c3(v: *const tuple_Block_ptr_Block_ptr_BranchHint) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_f682).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_49d8(v: *const tuple_Kind_Assumption_ca6c) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_b20f).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_20f6(v: *const tuple_Kind_587f) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_96a7).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5cf0(v: *const tuple_Kind_RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_373b).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_cf90(v: *const __Cr_tuple_UntaggedKind_InputAssumptions_b551d) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_b80c).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6943(v: *const tuple_JSPrimitiveKind_FeedbackSource) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_5304).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_e685(v: *const tuple_JSPrimitiveKind_240d) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_771e).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_17255(
    v: *const __Cr_tuple_Kind_Kind_a4ecc,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_Kind_54a12).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_263f(v: *const tuple_JSPrimitiveKind_e58c) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_5183).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_f7654(
    v: *const __Cr_tuple_Kind_e7b43,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_dfb9d).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_71ef7(
    v: *const __Cr_tuple_Kind_72346,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_38651).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_71_97dee(
    v: *const __Cr_tuple_Kind_FloatRepresentation_ebc3b,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_FloatRepresentation_6e2c4).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_71_6afe6(
    v: *const __Cr_tuple_Kind_FloatRepresentation_810fe,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_FloatRepresentation_8ffc1).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_eb0bc(
    v: *const __Cr_tuple_Kind_48505,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_f8a43).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_71_66a4e(
    v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_78fd2,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_78b4c).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_71_cab66(
    v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_10efb,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_7927d).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_aab7e(
    v: *const __Cr_tuple_Kind_6c71e,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_49441).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0879(v: *const tuple_Kind_TrustedPointerTagRange_i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_48e5).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9c88(v: *const tuple_Kind_2c52) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_0dc9).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d96c(v: *const tuple_Kind_d70f) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_2d2a).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_a578e(
    v: *const __Cr_tuple_Kind_Kind_86261,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_Kind_a8e87).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_71_ead8b(
    v: *const __Cr_tuple_Kind_TransformKind_i32_586b8,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_TransformKind_i32_debe4).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_71_a465c(
    v: *const __Cr_tuple_Kind_TransformKind_i32_b93b0,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_TransformKind_i32_cb7b2).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_AllocationType(v: *const tuple_Kind_AllocationType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Kind_AllocationType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_00e6(v: *const tuple_NumericKind_FloatRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_0fe0).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_InputAssumptions(v: *const tuple_Kind_InputAssumptions) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Kind_InputAssumptions).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_OpEffects_bool(v: *const tuple_OpEffects_bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_OpEffects_bool).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0b32d(
    v: *const __Cr_tuple_Kind_WordRepresentation_6e833,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_WordRepresentation_b99af).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0f9a8(
    v: *const __Cr_tuple_Kind_WordRepresentation_2ae12,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_WordRepresentation_b53eb).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c71e(v: *const tuple_01ab) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_2cbe).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6d4b(v: *const tuple_dd07) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_de77).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_77ae(v: *const tuple_fbcc) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_4fd5).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_dcfe(v: *const tuple_RegisterRepresentation_Type_bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_fa18).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_RegisterRepresentation(v: *const tuple_RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_RegisterRepresentation).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Mode(v: *const __Cr_tuple_Mode_45cdb) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Mode).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_c493a(
    v: *const __Cr_tuple_Kind_WordRepresentation_277d2,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_WordRepresentation_d832f).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_816fe(
    v: *const __Cr_tuple_Kind_6873d,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_b2e9c).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_u8_tuple_Kind_u8_ref_71_b6306(
    v: *const __Cr_tuple_Kind_u8_a0bba,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_u8_bb4ba).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Mode_Kind_LaneKind_u8_i32(v: *const tuple_Mode_Kind_LaneKind_u8_i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Mode_Kind_LaneKind_u8_i32).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_7792b(
    v: *const __Cr_tuple_Kind_563b9,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_c38e3).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_u8_u8(v: *const tuple_Kind_u8_u8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Kind_u8_u8).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_u8_tuple_Kind_u8_ref_71_e1d66(
    v: *const __Cr_tuple_Kind_u8_c2944,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_u8_04aef).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_89a5d(
    v: *const __Cr_tuple_Kind_eac9e,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_4c87d).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_array_u8_16(v: *const tuple_Kind_array_u8_16) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_Kind_array_u8_16).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_9086f(
    v: *const __Cr_tuple_Kind_80777,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_b65f6).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_9b8a8(
    v: *const __Cr_tuple_Kind_ae85e,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_941a8).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_7fbd9(
    v: *const __Cr_tuple_Kind_0c286,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_5ed6b).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_74f0c(
    v: *const __Cr_tuple_Kind_81e81,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_c337a).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_36d98(
    v: *const __Cr_tuple_Kind_22bbd,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_13bc1).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_1ad44(
    v: *const __Cr_tuple_Kind_05e19,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_a5806).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_a9c3a(
    v: *const __Cr_tuple_Kind_0e8ac,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_b4491).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_52b20(
    v: *const __Cr_tuple_Kind_5b1bf,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_8dcfe).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_4dbea(
    v: *const __Cr_tuple_Kind_1b4be,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_5bd43).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_43699(
    v: *const __Cr_tuple_Kind_33f18,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_41bd8).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_20402(
    v: *const __Cr_tuple_Kind_8a041,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_fdf31).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_1a3a4(
    v: *const __Cr_tuple_Kind_c5b21,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_79dc9).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_71_541f9(
    v: *const __Cr_tuple_Kind_LazyDeoptOnThrow_1692b,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_LazyDeoptOnThrow_e4fd9).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_313f(v: *const tuple_Kind_b784) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_1899).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_25a5(v: *const __Cr_tuple_UntaggedKind_InputAssumptions_7214e) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_bf21).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b0a5(v: *const tuple_Kind_3350) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_4991).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_adac3(
    v: *const __Cr_tuple_Kind_5a63d,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_55e01).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_9317c(
    v: *const __Cr_tuple_Kind_4b1bd,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_0f605).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_d6b75(
    v: *const __Cr_tuple_Kind_f31ea,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_tuple_Kind_55c01).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_e237(v: *const tuple_Kind_5b85) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_53fb).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0b774(
    v: *const __Cr_tuple_Kind_WordRepresentation_a6ea7,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_WordRepresentation_065e1).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0a298(
    v: *const __Cr_tuple_Kind_WordRepresentation_0499e,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_tuple_Kind_WordRepresentation_b23c6).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_NodeType(v: *const tuple_NodeType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_NodeType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ModuleTypeIndex(v: *const tuple_ModuleTypeIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ModuleTypeIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_68a6(v: *const tuple_ValueType_e5b7) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_97f0).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ValueType_TrapId(v: *const tuple_ValueType_TrapId) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ValueType_TrapId).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ValueType(v: *const tuple_ValueType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_tuple_ValueType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_bool_TrustedPointerTag(v: u8, vs: bool, vs_3: TrustedPointerTag) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool_TrustedPointerTag(vs, vs_3), rt::zeroed!(fast_hash_u8).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_bool(v: u8, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_u8).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_i32(v: *const u8, vs: i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_i32(vs), rt::zeroed!(fast_hash_u8).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_u8(v: u8, vs: u8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u8(vs), rt::zeroed!(fast_hash_u8).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8(v: u8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_u8).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u32(v: u32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_u32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_i32_BlockIndex_BranchHint(
    v: *const usize,
    vs: i32,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_BlockIndex_BranchHint(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_usize).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_u8(v: usize, vs: u8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u8(vs), rt::zeroed!(fast_hash_usize).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_819d(
    v: *const usize,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: usize,
    vs_7: base_Flags_Flag_u32_e813d,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_usize_usize_120c(vs, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash_usize).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_120c(
    v: *const usize,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: usize,
    vs_6: base_Flags_Flag_u32_e813d,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_usize_usize_54c0(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash_usize).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_54c0(
    v: *const usize,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: usize,
    vs_5: base_Flags_Flag_u32_e813d,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_usize_usize_usize_Flags_Flag_u32(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_usize).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_usize_Flags_Flag_u32(
    v: *const usize,
    vs: *const usize,
    vs_3: usize,
    vs_4: base_Flags_Flag_u32_e813d,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_usize_usize_Flags_Flag_u32(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_usize).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_Flags_Flag_u32(
    v: *const usize,
    vs: usize,
    vs_3: base_Flags_Flag_u32_e813d,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_usize_Flags_Flag_u32(vs, vs_3),
        rt::zeroed!(fast_hash_usize).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_Flags_Flag_u32(v: usize, vs: base_Flags_Flag_u32_e813d) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_Flags_Flag_u32(vs), rt::zeroed!(fast_hash_usize).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_NameRef_b85b(
    v: *const usize,
    vs: *const NameRef,
    vs_3: *const FeedbackSource,
    vs_4: bool,
    vs_5: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_NameRef_fc04(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_usize).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_EffectHandler(v: usize, vs: *const EffectHandler) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_EffectHandler(vs), rt::zeroed!(fast_hash_usize).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_OpIndex(v: usize, vs: OpIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_OpIndex(vs), rt::zeroed!(fast_hash_usize).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_Case(v: *const usize, vs: SwitchOp_Case) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_Case(vs), rt::zeroed!(fast_hash_usize).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u16_RegisterRepresentation(v: u16, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_RegisterRepresentation(vs), rt::zeroed!(fast_hash_u16).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Flags_Flag_u32(v: base_Flags_Flag_u32_e813d) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Flags_Flag_u32).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckMapsFlags_FeedbackSource(
    v: *const CheckMapsFlags,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_FeedbackSource(vs), rt::zeroed!(fast_hash_CheckMapsFlags).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_SharedFlag_bool(v: *const SharedFlag, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_SharedFlag).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_SharedFlag_0379(
    v: *const SharedFlag,
    vs: *const optional_AtomicMemoryOrder,
    vs_3: WriteBarrierKind,
    vs_4: ArraySetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_967e(vs, vs_3, vs_4), rt::zeroed!(fast_hash_SharedFlag).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_SharedFlag_AtomicMemoryOrder(v: *const SharedFlag, vs: AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_AtomicMemoryOrder(vs), rt::zeroed!(fast_hash_SharedFlag).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_SharedFlag(v: *const SharedFlag) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_SharedFlag).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_LazyDeoptOnThrow(v: *const LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_LazyDeoptOnThrow).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_241f(v: *const Vector_const_OpIndex, vs: *const bool, vs_3: BytecodeOffset) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_bool_BytecodeOffset(vs, vs_3),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple(v: Vector_const_OpIndex, vs: tuple) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_tuple(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a7ce(v: Vector_const_OpIndex, vs: *const tuple_bool_TrapId) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_bool_TrapId(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_bool(
    v: Vector_const_OpIndex,
    vs: *const tuple_bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_tuple_bool(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_080d(v: *const Vector_const_OpIndex, vs: *const tuple_const_i8_ptr) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_const_i8_ptr(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_cf88(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_const_DeoptimizeParameters_ptr,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6e89(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_04ff(v: *const Vector_const_OpIndex, vs: *const tuple_919a) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0d75(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2b5c(v: *const Vector_const_OpIndex, vs: *const tuple_0317) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_18f6(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f3e3(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_const_TSCallDescriptor_ptr,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_const_TSCallDescriptor_ptr(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_45bc(v: *const Vector_const_OpIndex, vs: *const tuple_c060) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_17b5(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b5f6(v: *const Vector_const_OpIndex, vs: *const tuple_const_ArrayType_ptr) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_const_ArrayType_ptr(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ed32(v: *const Vector_const_OpIndex, vs: *const tuple_3f4e) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b29f(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ac52(v: *const Vector_const_OpIndex, vs: *const tuple_a1a0) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_2a53(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_dfe1(v: *const Vector_const_OpIndex, vs: *const tuple_d707) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ec0d(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0468(v: *const Vector_const_OpIndex, vs: *const tuple_const_WasmGlobal_ptr) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_const_WasmGlobal_ptr(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9702(v: *const Vector_const_OpIndex, vs: *const tuple_i32_i32_bool) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_i32_i32_bool(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_35b9(v: *const Vector_const_OpIndex, vs: *const tuple_i32_5ef2) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_aadd(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_i32(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_tuple_i32(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0ad6(v: *const Vector_const_OpIndex, vs: *const tuple_array_u8_16) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_array_u8_16(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0222(v: *const Vector_const_OpIndex, vs: *const tuple_array_u8_32) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_array_u8_32(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_u8(v: Vector_const_OpIndex, vs: *const tuple_u8) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_tuple_u8(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_u32(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_u32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_tuple_u32(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_4253(v: *const Vector_const_OpIndex, vs: *const tuple_usize_NameRef_d430) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c7be(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_usize(
    v: Vector_const_OpIndex,
    vs: *const tuple_usize,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_usize(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ff6b(v: Vector_const_OpIndex, vs: *const tuple_u16_RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_u16_RegisterRepresentation(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b44f(v: Vector_const_OpIndex, vs: *const tuple_SharedFlag_bool) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_SharedFlag_bool(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c113(v: Vector_const_OpIndex, vs: *const tuple_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_LazyDeoptOnThrow(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7da3(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_Vector_Case_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6c1c(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c0de(v: Vector_const_OpIndex, vs: *const tuple_AbortReason) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_AbortReason(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_32dc(v: Vector_const_OpIndex, vs: *const tuple_AllocationType_c697) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_5ba0(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d7ce(v: Vector_const_OpIndex, vs: *const tuple_AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_AtomicMemoryOrder(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_4165(v: Vector_const_OpIndex, vs: *const tuple_ConvertReceiverMode) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ConvertReceiverMode(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_29d0(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_CreateArgumentsType_i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_CreateArgumentsType_i32(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5c8f(v: Vector_const_OpIndex, vs: *const tuple_ElementsKind) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ElementsKind(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6fad(v: Vector_const_OpIndex, vs: *const tuple_ExternalArrayType) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ExternalArrayType(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8d80(v: *const Vector_const_OpIndex, vs: *const tuple_Handle_FeedbackCell) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_Handle_FeedbackCell(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a903(v: Vector_const_OpIndex, vs: *const tuple_Conversion_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ff8d(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8154(v: Vector_const_OpIndex, vs: *const tuple_RootIndex) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_RootIndex(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aee1(v: Vector_const_OpIndex, vs: *const tuple_ExternalPointerTagRange) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ExternalPointerTagRange(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b9c8(v: *const Vector_const_OpIndex, vs: *const tuple_28dc) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_f82e(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2f3c(v: Vector_const_OpIndex, vs: *const tuple_ZoneCompactSet_MapRef) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ZoneCompactSet_MapRef(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f5df(v: Vector_const_OpIndex, vs: *const tuple_CheckForNull_SharedFlag) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_CheckForNull_SharedFlag(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b0c9(v: *const Vector_const_OpIndex, vs: *const tuple_ElementsTransition) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ElementsTransition(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a838(v: *const Vector_const_OpIndex, vs: *const tuple_0ef5) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_80bf(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f84f(v: *const Vector_const_OpIndex, vs: *const tuple_FeedbackSource) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_FeedbackSource(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_275c(v: *const Vector_const_OpIndex, vs: *const tuple_71b1) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_8d40(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ff17(v: *const Vector_const_OpIndex, vs: *const tuple_NameRef_98d9) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_adb7(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_71d1(v: Vector_const_OpIndex, vs: *const tuple_StackCheckKind) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_StackCheckKind(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_56f0(v: Vector_const_OpIndex, vs: *const tuple_TrapId) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_TrapId(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c6bd(v: *const Vector_const_OpIndex, vs: *const tuple_WasmTypeCheckConfig) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_WasmTypeCheckConfig(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d3bb(v: *const Vector_const_OpIndex, vs: *const __Cr_tuple_Kind_i32_0c2ac) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_i32_tuple_Kind_i32_ref_71_cc1a6(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7d4a(v: *const Vector_const_OpIndex, vs: *const tuple_BinOp_b903) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0ca3(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b360(v: Vector_const_OpIndex, vs: *const tuple_BinOp_5d39) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_80b6(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_41be(v: Vector_const_OpIndex, vs: *const tuple_BinOp_ValueType_f902) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_007b(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_878d(v: *const Vector_const_OpIndex, vs: *const __Cr_tuple_Kind_i32_6d9b6) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_i32_tuple_Kind_i32_ref_71_1dd59(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_d9bd4(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_5f01f,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_6111e(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_83453(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_e85de,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_43c1d(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_773d0(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_f707a,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_c57a0(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6865(v: *const Vector_const_OpIndex, vs: *const tuple_Block_ptr_bool) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_Block_ptr_bool(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f197(v: *const Vector_const_OpIndex, vs: *const tuple_Block_ptr_3aa7) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b9a5(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0823(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_Block_ptr_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_45c3(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_338a(v: Vector_const_OpIndex, vs: *const tuple_Kind_Assumption_ca6c) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_49d8(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_36be(v: *const Vector_const_OpIndex, vs: *const tuple_Kind_587f) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_20f6(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_27cb(v: Vector_const_OpIndex, vs: *const tuple_Kind_RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_5cf0(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d2bc(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_UntaggedKind_InputAssumptions_b551d,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_cf90(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_70c8(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_JSPrimitiveKind_FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6943(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_edb8(v: *const Vector_const_OpIndex, vs: *const tuple_JSPrimitiveKind_240d) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_e685(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a926(v: Vector_const_OpIndex, vs: *const __Cr_tuple_Kind_Kind_a4ecc) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_17255(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6951(v: Vector_const_OpIndex, vs: *const tuple_JSPrimitiveKind_e58c) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_263f(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_b105c(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_e7b43,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_f7654(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_d24e3(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_72346,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_71ef7(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_4f41(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_FloatRepresentation_ebc3b,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_71_97dee(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ec76(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_FloatRepresentation_810fe,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_FloatRepresentation_tuple_Kind_FloatRepresentation_ref_71_6afe6(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_5b4b1(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_48505,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_eb0bc(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a674(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_LazyDeoptOnThrow_78fd2,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_71_66a4e(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ed79(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_LazyDeoptOnThrow_10efb,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_71_cab66(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_bfc96(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_6c71e,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_aab7e(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9ba9(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_Kind_TrustedPointerTagRange_i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0879(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ae90(v: *const Vector_const_OpIndex, vs: *const tuple_Kind_2c52) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_9c88(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9cb5(v: *const Vector_const_OpIndex, vs: *const tuple_Kind_d70f) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_d96c(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_08a1(v: *const Vector_const_OpIndex, vs: *const __Cr_tuple_Kind_Kind_86261) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_a578e(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_e833(
    v: *const Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_TransformKind_i32_586b8,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_71_ead8b(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f84c(
    v: *const Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_TransformKind_i32_b93b0,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_TransformKind_i32_tuple_Kind_TransformKind_i32_ref_71_a465c(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d37d(v: Vector_const_OpIndex, vs: *const tuple_Kind_AllocationType) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_Kind_AllocationType(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_913f(
    v: Vector_const_OpIndex,
    vs: *const tuple_NumericKind_FloatRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_00e6(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_dcae(v: Vector_const_OpIndex, vs: *const tuple_Kind_InputAssumptions) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_Kind_InputAssumptions(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6410(v: Vector_const_OpIndex, vs: *const tuple_OpEffects_bool) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_OpEffects_bool(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c938(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_WordRepresentation_6e833,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0b32d(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_4643(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_WordRepresentation_2ae12,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0f9a8(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c6bf(v: Vector_const_OpIndex, vs: *const tuple_01ab) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c71e(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bbd7(v: *const Vector_const_OpIndex, vs: *const tuple_dd07) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6d4b(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_37c3(v: Vector_const_OpIndex, vs: *const tuple_fbcc) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_77ae(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_3857(
    v: Vector_const_OpIndex,
    vs: *const tuple_RegisterRepresentation_Type_bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_dcfe(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_1d98(v: Vector_const_OpIndex, vs: *const tuple_RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_RegisterRepresentation(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_Mode(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Mode_45cdb,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_tuple_Mode(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_58dc(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_WordRepresentation_277d2,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_c493a(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_20973(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_6873d,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_816fe(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a8fd(v: Vector_const_OpIndex, vs: *const __Cr_tuple_Kind_u8_a0bba) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_u8_tuple_Kind_u8_ref_71_b6306(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_428a(
    v: *const Vector_const_OpIndex,
    vs: *const tuple_Mode_Kind_LaneKind_u8_i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_Mode_Kind_LaneKind_u8_i32(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_206b0(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_563b9,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_7792b(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_3b92(v: Vector_const_OpIndex, vs: *const tuple_Kind_u8_u8) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_Kind_u8_u8(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_64b7(v: Vector_const_OpIndex, vs: *const __Cr_tuple_Kind_u8_c2944) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_u8_tuple_Kind_u8_ref_71_e1d66(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_d7efb(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_eac9e,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_89a5d(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a4cf(v: *const Vector_const_OpIndex, vs: *const tuple_Kind_array_u8_16) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_Kind_array_u8_16(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_46361(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_80777,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_9086f(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_2d812(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_ae85e,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_9b8a8(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_45d77(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_0c286,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_7fbd9(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_55f1f(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_81e81,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_74f0c(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_cd2d3(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_22bbd,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_36d98(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_32f90(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_05e19,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_1ad44(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_50eb8(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_0e8ac,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_a9c3a(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_38310(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_5b1bf,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_52b20(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_f9a53(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_1b4be,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_4dbea(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_9277b(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_33f18,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_43699(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_02392(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_8a041,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_20402(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_f74a7(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_c5b21,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_1a3a4(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0767(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_LazyDeoptOnThrow_1692b,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_tuple_Kind_LazyDeoptOnThrow_ref_71_541f9(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7956(v: *const Vector_const_OpIndex, vs: *const tuple_Kind_b784) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_313f(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0ca4(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_UntaggedKind_InputAssumptions_7214e,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_25a5(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bfdc(v: Vector_const_OpIndex, vs: *const tuple_Kind_3350) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b0a5(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_4fb8d(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_5a63d,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_adac3(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_e7a3f(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_4b1bd,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_9317c(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_c223c(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_f31ea,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_tuple_Kind_ref_71_d6b75(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b6ff(v: *const Vector_const_OpIndex, vs: *const tuple_Kind_5b85) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_e237(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_3510(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_WordRepresentation_a6ea7,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0b774(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_eb6d(
    v: Vector_const_OpIndex,
    vs: *const __Cr_tuple_Kind_WordRepresentation_0499e,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_tuple_Kind_WordRepresentation_tuple_Kind_WordRepresentation_ref_71_0a298(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a8d9(v: Vector_const_OpIndex, vs: *const tuple_NodeType) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_NodeType(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f646(v: Vector_const_OpIndex, vs: *const tuple_ModuleTypeIndex) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ModuleTypeIndex(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c9a1(v: Vector_const_OpIndex, vs: *const tuple_ValueType_e5b7) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_68a6(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_fced(v: Vector_const_OpIndex, vs: *const tuple_ValueType_TrapId) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ValueType_TrapId(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d78f(v: Vector_const_OpIndex, vs: *const tuple_ValueType) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_tuple_ValueType(vs),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_u32(v: *const Vector_const_OpIndex, vs: u32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u32(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_usize(v: Vector_const_OpIndex, vs: usize) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_usize(vs), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7183(v: Vector_const_OpIndex, vs: BlockIndex, vs_3: bool) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_BlockIndex_bool(vs, vs_3),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0ce3(v: Vector_const_OpIndex, vs: BlockIndex, vs_3: BranchHint) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_BlockIndex_BranchHint(vs, vs_3),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8778(
    v: *const Vector_const_OpIndex,
    vs: *const BlockIndex,
    vs_3: *const BlockIndex,
    vs_4: Vector_EffectHandler,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_BlockIndex_9ce8(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aa54(
    v: Vector_const_OpIndex,
    vs: BlockIndex,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_BlockIndex_BlockIndex_BranchHint(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_af7c(
    v: *const Vector_const_OpIndex,
    vs: *const TSCallDescriptor,
    vs_3: OpEffects,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_TSCallDescriptor_OpEffects(vs, vs_3),
        rt::zeroed!(fast_hash_Vector_const_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex(v: Vector_const_OpIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Vector_const_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_EffectHandler(v: Vector_EffectHandler) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Vector_EffectHandler).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_Case_Block_ptr_BranchHint(
    v: *const Vector_Case,
    vs: *mut Block,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Block_ptr_BranchHint(vs, vs_3),
        rt::zeroed!(fast_hash_Vector_Case).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_AbortReason(v: AbortReason) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_AbortReason).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_AllocationAlignment(v: AllocationAlignment) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_AllocationAlignment).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_AllocationType_f745(v: AllocationType, vs: AllocationAlignment) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_AllocationAlignment(vs),
        rt::zeroed!(fast_hash_AllocationType).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_AllocationType(v: AllocationType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_AllocationType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_AtomicMemoryOrder(v: AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_AtomicMemoryOrder).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BranchHint_Implementation(v: BranchHint, vs: SelectOp_Implementation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_Implementation(vs), rt::zeroed!(fast_hash_BranchHint).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BranchHint(v: BranchHint) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_BranchHint).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BytecodeOffset(v: BytecodeOffset) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_BytecodeOffset).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5c6b(
    v: *const CodeEntrypointTag,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: *const usize,
    vs_7: usize,
    vs_8: base_Flags_Flag_u32_e813d,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_usize_usize_819d(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(fast_hash_CodeEntrypointTag).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ConvertReceiverMode(v: ConvertReceiverMode) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ConvertReceiverMode).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CreateArgumentsType_i32(v: *const CreateArgumentsType, vs: i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_i32(vs), rt::zeroed!(fast_hash_CreateArgumentsType).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ElementsKind(v: ElementsKind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ElementsKind).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ExternalArrayType(v: ExternalArrayType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ExternalArrayType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Handle_FeedbackCell(v: Handle_FeedbackCell) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Handle_FeedbackCell).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_MaybeHandle_Map_MaybeHandle_Map(
    v: *const MaybeHandle_Map,
    vs: MaybeHandle_Map,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_MaybeHandle_Map(vs),
        rt::zeroed!(fast_hash_MaybeHandle_Map).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_MaybeHandle_Map(v: MaybeHandle_Map) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_MaybeHandle_Map).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Conversion_LazyDeoptOnThrow(
    v: Object_Conversion,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_LazyDeoptOnThrow(vs), rt::zeroed!(fast_hash_Conversion).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RootIndex(v: RootIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_RootIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ExternalPointerTagRange(v: ExternalPointerTagRange) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ExternalPointerTagRange).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_TrustedPointerTagRange_i32(v: *const TrustedPointerTagRange, vs: i32) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_i32(vs), rt::zeroed!(fast_hash_TrustedPointerTagRange).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_TrustedPointerTag(v: TrustedPointerTag) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_TrustedPointerTag).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_38ec(
    v: *const ZoneCompactSet_MapRef,
    vs: *const CheckMapsFlags,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_CheckMapsFlags_FeedbackSource(vs, vs_3),
        rt::zeroed!(fast_hash_ZoneCompactSet_MapRef).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ZoneCompactSet_MapRef(v: ZoneCompactSet_MapRef) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ZoneCompactSet_MapRef).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_b74b(
    v: *const CallDescriptor_Kind,
    vs: *const CodeEntrypointTag,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: *const usize,
    vs_7: *const usize,
    vs_8: usize,
    vs_9: base_Flags_Flag_u32_e813d,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_5c6b(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8, vs_9),
        rt::zeroed!(turboshaft_fast_hash_Kind_66ddb).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_26a6(v: *const CheckForMinusZeroMode, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FeedbackSource(vs),
        rt::zeroed!(fast_hash_CheckForMinusZeroMode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForMinusZeroMode(v: CheckForMinusZeroMode) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_CheckForMinusZeroMode).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_30c6(
    v: CheckForNull,
    vs: *const optional_AtomicMemoryOrder,
    vs_3: WriteBarrierKind,
    vs_4: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_1f55(vs, vs_3, vs_4), rt::zeroed!(fast_hash_CheckForNull).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_6837(v: CheckForNull, vs: *const optional_AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_optional_AtomicMemoryOrder(vs),
        rt::zeroed!(fast_hash_CheckForNull).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_SharedFlag(v: CheckForNull, vs: *const SharedFlag) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_SharedFlag(vs), rt::zeroed!(fast_hash_CheckForNull).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_AtomicMemoryOrder(v: CheckForNull, vs: AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_AtomicMemoryOrder(vs), rt::zeroed!(fast_hash_CheckForNull).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ElementsTransition(v: *const ElementsTransition) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ElementsTransition).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_88ea(v: *const ElementsTransitionWithMultipleSources) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_2dab).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FeedbackSource_d386(
    v: *const FeedbackSource,
    vs: bool,
    vs_3: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_bool_LazyDeoptOnThrow(vs, vs_3),
        rt::zeroed!(fast_hash_FeedbackSource).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FeedbackSource_b604(v: *const FeedbackSource, vs: CheckForMinusZeroMode) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_CheckForMinusZeroMode(vs),
        rt::zeroed!(fast_hash_FeedbackSource).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FeedbackSource(v: *const FeedbackSource) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_FeedbackSource).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9116(v: *const GrowFastElementsMode, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FeedbackSource(vs),
        rt::zeroed!(fast_hash_GrowFastElementsMode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_MemoryAccessKind_ecfe(v: MemoryAccessKind, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_RegisterRepresentation(vs),
        rt::zeroed!(fast_hash_MemoryAccessKind).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_NameRef_fc04(
    v: *const NameRef,
    vs: *const FeedbackSource,
    vs_3: bool,
    vs_4: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FeedbackSource_d386(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_NameRef).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_NameRef_c876(
    v: *const NameRef,
    vs: *const WeakHomomorphicFixedArrayRef,
    vs_3: *const i32,
    vs_4: *const bool,
    vs_5: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0e88(vs, vs_3, vs_4, vs_5), rt::zeroed!(fast_hash_NameRef).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_StackCheckKind(v: StackCheckKind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_StackCheckKind).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_TrapId(v: TrapId) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_TrapId).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_WasmTypeCheckConfig(v: *const WasmTypeCheckConfig) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_WasmTypeCheckConfig).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0e88(
    v: *const WeakHomomorphicFixedArrayRef,
    vs: *const i32,
    vs_3: *const bool,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_bool_FeedbackSource(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_WeakHomomorphicFixedArrayRef).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_WriteBarrierKind_7e26(
    v: *const WriteBarrierKind,
    vs: *const optional_AtomicMemoryOrder,
    vs_3: i32,
    vs_4: u8,
    vs_5: bool,
    vs_6: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_d216(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash_WriteBarrierKind).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_WriteBarrierKind_Kind_WriteBarrierKind_ref_Kind_ref_71_dbe9a(
    v: WriteBarrierKind,
    vs: ArraySetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_3b67a(vs),
        rt::zeroed!(fast_hash_WriteBarrierKind).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_WriteBarrierKind_Kind_WriteBarrierKind_ref_Kind_ref_71_d5376(
    v: WriteBarrierKind,
    vs: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_47f9c(vs),
        rt::zeroed!(fast_hash_WriteBarrierKind).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_i32_Kind_ref_i32_ref_71_fd9ed(
    v: *const ArgumentsLengthOp_Kind,
    vs: i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_i32(vs), rt::zeroed!(turboshaft_fast_hash_Kind_29957).call(*v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_3b67a(v: ArraySetOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_cebde).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BinOp_f331(
    v: *const AtomicRMWOp_BinOp,
    vs: *const *const StructType,
    vs_3: *const ModuleTypeIndex,
    vs_4: i32,
    vs_5: CheckForNull,
    vs_6: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_e272(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash_BinOp).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BinOp_6478(
    v: AtomicRMWOp_BinOp,
    vs: RegisterRepresentation,
    vs_3: MemoryRepresentation,
    vs_4: MemoryAccessKind,
    vs_5: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_aefc(vs, vs_3, vs_4, vs_5), rt::zeroed!(fast_hash_BinOp).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BinOp_ValueType_982c(
    v: AtomicRMWOp_BinOp,
    vs: ValueType,
    vs_3: *const SharedFlag,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_ValueType_f751(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_BinOp).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_i32_Kind_ref_i32_ref_71_3bae2(
    v: *const AtomicWord32PairOp_Kind,
    vs: i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_i32(vs), rt::zeroed!(turboshaft_fast_hash_Kind_867f7).call(*v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_ad90b(v: BigIntBinopOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_56928).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_5d7f2(v: BigIntComparisonOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_8d69d).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_a6d4d(v: BigIntUnaryOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_32988).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_bool(v: *mut Block, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_Block_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_Vector_EffectHandler(
    v: *const *mut Block,
    vs: Vector_EffectHandler,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_Vector_EffectHandler(vs), rt::zeroed!(fast_hash_Block_ptr).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_BranchHint(v: *mut Block, vs: BranchHint) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_BranchHint(vs), rt::zeroed!(fast_hash_Block_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_96e1(
    v: *const *mut Block,
    vs: *const *mut Block,
    vs_3: Vector_EffectHandler,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Block_ptr_Vector_EffectHandler(vs, vs_3),
        rt::zeroed!(fast_hash_Block_ptr).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_Block_ptr_BranchHint(
    v: *const *mut Block,
    vs: *mut Block,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Block_ptr_BranchHint(vs, vs_3),
        rt::zeroed!(fast_hash_Block_ptr).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr(v: *mut Block) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Block_ptr).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_bool(v: BlockIndex, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_BlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_usize(v: BlockIndex, vs: usize) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_usize(vs), rt::zeroed!(fast_hash_BlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_Vector_EffectHandler(
    v: *const BlockIndex,
    vs: Vector_EffectHandler,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_EffectHandler(vs),
        rt::zeroed!(fast_hash_BlockIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_BranchHint(v: BlockIndex, vs: BranchHint) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_BranchHint(vs), rt::zeroed!(fast_hash_BlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_9ce8(
    v: *const BlockIndex,
    vs: *const BlockIndex,
    vs_3: Vector_EffectHandler,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_BlockIndex_Vector_EffectHandler(vs, vs_3),
        rt::zeroed!(fast_hash_BlockIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_BlockIndex_BranchHint(
    v: BlockIndex,
    vs: BlockIndex,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_BlockIndex_BranchHint(vs, vs_3),
        rt::zeroed!(fast_hash_BlockIndex).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Assumption_f02d(
    v: ChangeOp_Assumption,
    vs: RegisterRepresentation,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_7192(vs, vs_3), rt::zeroed!(fast_hash_Assumption).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_Assumption_4877(
    v: ChangeOp_Kind,
    vs: ChangeOp_Assumption,
    vs_3: RegisterRepresentation,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Assumption_f02d(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_Kind_edfd4).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_dc38(
    v: *const ChangeOrDeoptOp_Kind,
    vs: *const CheckForMinusZeroMode,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_26a6(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_Kind_3e36b).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_RegisterRepresentation(v: ComparisonOp_Kind, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_RegisterRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_17989).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_InputAssumptions_InputAssumptions_ref_71_88b73(
    v: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_InputAssumptions_e7bba).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_UntaggedKind_InputAssumptions_UntaggedKind_ref_InputAssumptions_ref_71_65594(
    v: ConvertJSPrimitiveToUntaggedOp_UntaggedKind,
    vs: ConvertJSPrimitiveToUntaggedOp_InputAssumptions,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_InputAssumptions_InputAssumptions_ref_71_88b73(vs),
        rt::zeroed!(turboshaft_fast_hash_UntaggedKind_01abf).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_JSPrimitiveKind_FeedbackSource(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FeedbackSource(vs),
        rt::zeroed!(turboshaft_fast_hash_JSPrimitiveKind_07924).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_JSPrimitiveKind_0076(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    vs: *const ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    vs_3: *const CheckForMinusZeroMode,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_UntaggedKind_0693(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_JSPrimitiveKind_07924).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_UntaggedKind_0693(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    vs: *const CheckForMinusZeroMode,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_26a6(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_UntaggedKind_8beea).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_Kind_ref_Kind_ref_71_06002(
    v: ConvertOp_Kind,
    vs: ConvertOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_becb7(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_f83b2).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_becb7(v: ConvertOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_f83b2).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b1a8(
    v: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    vs: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_CheckForMinusZeroMode(vs),
        rt::zeroed!(turboshaft_fast_hash_InputInterpretation_6c755).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_JSPrimitiveKind_c0fa(
    v: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    vs: RegisterRepresentation,
    vs_3: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    vs_4: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_eadb(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_JSPrimitiveKind_cb0b9).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8c4b(
    v: *const ConvertWordToSmiOrDeoptOp_InputInterpretation,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FeedbackSource(vs),
        rt::zeroed!(turboshaft_fast_hash_InputInterpretation_9a5b6).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_ae922(v: DoubleArrayMinMaxOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_c9d8d).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_EffectHandler(v: *const EffectHandler) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine(),
        fast_hash_EffectHandler::call(&mut rt::zeroed!(fast_hash_EffectHandler), v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_8a4cd(v: FindOrderedHashEntryOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_078fd).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_FloatRepresentation_Kind_ref_FloatRepresentation_ref_71_31cc3(
    v: FloatBinopOp_Kind,
    vs: FloatRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FloatRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_0ed5b).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9faa(v: FloatRepresentation, vs: WordRepresentation) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(fast_hash_FloatRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FloatRepresentation(v: FloatRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_FloatRepresentation).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_FloatRepresentation_Kind_ref_FloatRepresentation_ref_71_710c8(
    v: FloatUnaryOp_Kind,
    vs: FloatRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FloatRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_53686).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_e7c9d(v: FrameConstantOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_be2da).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_LazyDeoptOnThrow_Kind_ref_LazyDeoptOnThrow_ref_71_0399b(
    v: GenericBinopOp_Kind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_LazyDeoptOnThrow(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_9d4a7).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_LazyDeoptOnThrow_Kind_ref_LazyDeoptOnThrow_ref_71_78abe(
    v: GenericUnopOp_Kind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_LazyDeoptOnThrow(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_c5616).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_90d2b(v: JSStackCheckOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_9ad18).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_TrustedPointerTagRange_i32(
    v: *const LoadOp_Kind,
    vs: *const TrustedPointerTagRange,
    vs_3: i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_TrustedPointerTagRange_i32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_Kind_cf330).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_5d75(
    v: *const LoadOp_Kind,
    vs: *const MemoryRepresentation,
    vs_3: *const WriteBarrierKind,
    vs_4: *const optional_AtomicMemoryOrder,
    vs_5: i32,
    vs_6: u8,
    vs_7: bool,
    vs_8: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_f0d5(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(turboshaft_fast_hash_Kind_cf330).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_3b93(
    v: *const LoadOp_Kind,
    vs: *const MemoryRepresentation,
    vs_3: *const RegisterRepresentation,
    vs_4: i32,
    vs_5: u8,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_beb9(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_Kind_cf330).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_LaneKind_u8_i32(
    v: *const LoadOp_Kind,
    vs: *const Simd128LaneMemoryOp_LaneKind,
    vs_3: *const u8,
    vs_4: i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_LaneKind_u8_i32(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_Kind_cf330).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_Kind_ref_Kind_ref_71_f8b85(
    v: LoadOp_Kind,
    vs: Simd128LoadPairDeinterleaveOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_0ec7c(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_cf330).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_TransformKind_i32_Kind_ref_TransformKind_ref_i32_ref_71_f07ef(
    v: *const LoadOp_Kind,
    vs: *const Simd128LoadTransformOp_TransformKind,
    vs_3: i32,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_TransformKind_i32_TransformKind_ref_i32_ref_71_9a83d(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_Kind_cf330).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_TransformKind_i32_Kind_ref_TransformKind_ref_i32_ref_71_97680(
    v: *const LoadOp_Kind,
    vs: *const Simd256LoadTransformOp_TransformKind,
    vs_3: i32,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_TransformKind_i32_TransformKind_ref_i32_ref_71_30e42(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_Kind_cf330).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2f3a(
    v: MemoryRepresentation,
    vs: MemoryAccessKind,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_MemoryAccessKind_ecfe(vs, vs_3),
        rt::zeroed!(fast_hash_MemoryRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f0d5(
    v: *const MemoryRepresentation,
    vs: *const WriteBarrierKind,
    vs_3: *const optional_AtomicMemoryOrder,
    vs_4: i32,
    vs_5: u8,
    vs_6: bool,
    vs_7: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_WriteBarrierKind_7e26(vs, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(fast_hash_MemoryRepresentation).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_beb9(
    v: *const MemoryRepresentation,
    vs: *const RegisterRepresentation,
    vs_3: i32,
    vs_4: u8,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_RegisterRepresentation_i32_u8(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_MemoryRepresentation).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_AllocationType(v: NewArrayOp_Kind, vs: AllocationType) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_AllocationType(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_9157c).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_NumericKind_FloatRepresentation(v: NumericKind, vs: FloatRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_FloatRepresentation(vs), rt::zeroed!(fast_hash_NumericKind).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_InputAssumptions_InputAssumptions_ref_71_ce4e3(
    v: ObjectIsOp_InputAssumptions,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_InputAssumptions_16a01).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_InputAssumptions(v: ObjectIsOp_Kind, vs: ObjectIsOp_InputAssumptions) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_InputAssumptions_InputAssumptions_ref_71_ce4e3(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_c87f1).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpEffects_bool(v: OpEffects, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_OpEffects).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpEffects(v: OpEffects) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_OpEffects).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpIndex_i32_81e0(
    v: *const OpIndex,
    vs: i32,
    vs_3: ModuleTypeIndex,
    vs_4: u8,
    vs_5: bool,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_ModuleTypeIndex_u8_bool(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpIndex(v: OpIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_62d7(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const bool,
    vs_4: BytecodeOffset,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_241f(vs, vs_3, vs_4), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_83cd(v: *const Opcode, vs: Vector_const_OpIndex, vs_3: tuple) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_35db(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_bool_TrapId,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a7ce(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a05f(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_bool,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_bool(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_8062(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_const_i8_ptr,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_080d(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a9c6(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_const_DeoptimizeParameters_ptr,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_cf88(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_73fc(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_919a,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_04ff(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_879f(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_0317,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_2b5c(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a26f(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_const_TSCallDescriptor_ptr,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_f3e3(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5beb(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_c060,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_45bc(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_22c7(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_const_ArrayType_ptr,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b5f6(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_18f8(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_3f4e,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ed32(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_559f(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_a1a0,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ac52(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3c7f(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_d707,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_dfe1(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_e391(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_const_WasmGlobal_ptr,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0468(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f939(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_i32_i32_bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_9702(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f03d(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_i32_5ef2,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_35b9(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_56d2(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_i32(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_80b9(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_array_u8_16,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0ad6(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_65f2(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_array_u8_32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0222(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_339a(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_u8,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_u8(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_cd11(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_u32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_u32(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_8d91(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_usize_NameRef_d430,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_4253(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1123(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_usize,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_usize(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3f88(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_u16_RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ff6b(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f8f1(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_SharedFlag_bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b44f(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_6e70(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c113(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f4e4(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Vector_Case_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_7da3(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f984(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_AbortReason,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c0de(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3fc3(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_AllocationType_c697,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_32dc(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5cad(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_d7ce(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3571(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ConvertReceiverMode,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_4165(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d109(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_CreateArgumentsType_i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_29d0(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_85fe(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ElementsKind,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_5c8f(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_105e(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ExternalArrayType,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6fad(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_022b(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Handle_FeedbackCell,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_8d80(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9329(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_Conversion_LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a903(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_fa51(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_RootIndex,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_8154(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_6ecc(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ExternalPointerTagRange,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_aee1(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_34cc(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_28dc,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b9c8(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_7351(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ZoneCompactSet_MapRef,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_2f3c(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c3cb(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_CheckForNull_SharedFlag,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_f5df(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5805(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_ElementsTransition,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b0c9(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3455(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_0ef5,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a838(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5d5a(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_f84f(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_b67e(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_71b1,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_275c(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f1ef(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_NameRef_98d9,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ff17(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c79d(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_StackCheckKind,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_71d1(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_0c40(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_TrapId,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_56f0(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_695d(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_WasmTypeCheckConfig,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c6bd(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_83d7(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_i32_0c2ac,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_d3bb(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f2d0(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_BinOp_b903,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_7d4a(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_8e23(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_BinOp_5d39,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b360(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_0186(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_BinOp_ValueType_f902,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_41be(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5e2b(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_i32_6d9b6,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_878d(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_feb2(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_5f01f,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_d9bd4(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_08fb(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_e85de,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_83453(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d409(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_f707a,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_773d0(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_914f(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Block_ptr_bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6865(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_761e(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Block_ptr_3aa7,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_f197(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_05c1(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Block_ptr_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0823(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_29d1(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_Kind_Assumption_ca6c,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_338a(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_85f4(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Kind_587f,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_36be(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_43e5(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_Kind_RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_27cb(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_7c2d(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_UntaggedKind_InputAssumptions_b551d,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_d2bc(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_79c2(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_JSPrimitiveKind_FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_70c8(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_92da(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_JSPrimitiveKind_240d,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_edb8(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d0d7(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_Kind_a4ecc,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a926(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1c15(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_JSPrimitiveKind_e58c,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6951(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_bc3b(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_e7b43,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_b105c(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_789e(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_72346,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_d24e3(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f8ec(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_FloatRepresentation_ebc3b,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_4f41(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9bc6(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_FloatRepresentation_810fe,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ec76(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_b76e(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_48505,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_5b4b1(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_da33(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_LazyDeoptOnThrow_78fd2,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a674(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d40f(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_LazyDeoptOnThrow_10efb,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ed79(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_bc4a(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_6c71e,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_bfc96(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_ab3b(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Kind_TrustedPointerTagRange_i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_9ba9(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_37bf(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Kind_2c52,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_ae90(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_262c(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Kind_d70f,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_9cb5(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_05fb(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_Kind_86261,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_08a1(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3521(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_TransformKind_i32_586b8,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_e833(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_4ef1(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_TransformKind_i32_b93b0,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_f84c(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_7da5(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_Kind_AllocationType,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_d37d(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c776(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_NumericKind_FloatRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_913f(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c1b8(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_Kind_InputAssumptions,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_dcae(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1727(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_OpEffects_bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_6410(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d64b(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_WordRepresentation_6e833,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c938(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d7e5(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_WordRepresentation_2ae12,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_4643(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_dbce(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_01ab,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c6bf(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_862b(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_dd07,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bbd7(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_561c(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_fbcc,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_37c3(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_2f5d(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_RegisterRepresentation_Type_bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_3857(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_2432(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_1d98(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a753(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Mode_45cdb,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_Mode(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5483(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_WordRepresentation_277d2,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_58dc(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_0d49(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_6873d,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_20973(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_19fc(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_u8_a0bba,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a8fd(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3072(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Mode_Kind_LaneKind_u8_i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_428a(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_660e(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_563b9,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_206b0(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1156(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_Kind_u8_u8,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_3b92(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1029(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_u8_c2944,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_64b7(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_14ef(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_eac9e,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_d7efb(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5425(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Kind_array_u8_16,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a4cf(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_8ab4(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_80777,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_46361(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3289(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_ae85e,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_2d812(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_fbe2(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_0c286,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_45d77(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_525c(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_81e81,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_55f1f(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1963(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_22bbd,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_cd2d3(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c75c(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_05e19,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_32f90(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d5a8(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_0e8ac,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_50eb8(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_2584(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_5b1bf,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_38310(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a96d(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_1b4be,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_f9a53(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_83bf(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_33f18,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_9277b(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_2322(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_8a041,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_02392(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3ccd(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_c5b21,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_f74a7(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_aec8(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_LazyDeoptOnThrow_1692b,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0767(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c1a9(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Kind_b784,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_7956(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_6b39(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_UntaggedKind_InputAssumptions_7214e,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0ca4(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_74e9(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_Kind_3350,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bfdc(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_33bb(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_5a63d,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_4fb8d(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_2689(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_4b1bd,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_e7a3f(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_25da(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_f31ea,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_tuple_Kind_Vector_const_OpIndex_ref_tuple_Kind_ref_71_c223c(
            vs, vs_3,
        ),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_e2bb(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const tuple_Kind_5b85,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_b6ff(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5c95(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_WordRepresentation_a6ea7,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_3510(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_e8e7(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const __Cr_tuple_Kind_WordRepresentation_0499e,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_eb6d(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_6202(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_NodeType,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_a8d9(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9850(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ModuleTypeIndex,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_f646(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_bb41(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ValueType_e5b7,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_c9a1(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1ace(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ValueType_TrapId,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_fced(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9b5f(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: *const tuple_ValueType,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_d78f(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_Vector_const_OpIndex_u32(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: u32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_u32(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_e972(v: *const Opcode, vs: Vector_const_OpIndex, vs_3: usize) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Vector_const_OpIndex_usize(vs, vs_3),
        rt::zeroed!(fast_hash_Opcode).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_fc42(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: BlockIndex,
    vs_4: bool,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_7183(vs, vs_3, vs_4), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9729(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_0ce3(vs, vs_3, vs_4), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f805(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const BlockIndex,
    vs_4: *const BlockIndex,
    vs_5: Vector_EffectHandler,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_8778(vs, vs_3, vs_4, vs_5), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3ed2(
    v: *const Opcode,
    vs: Vector_const_OpIndex,
    vs_3: BlockIndex,
    vs_4: BlockIndex,
    vs_5: BranchHint,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_aa54(vs, vs_3, vs_4, vs_5), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a496(
    v: *const Opcode,
    vs: *const Vector_const_OpIndex,
    vs_3: *const TSCallDescriptor,
    vs_4: OpEffects,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_af7c(vs, vs_3, vs_4), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_Vector_const_OpIndex(v: *const Opcode, vs: Vector_const_OpIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_Vector_const_OpIndex(vs), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_V_Word32_bool(v: *const Opcode, vs: V_Word32, vs_3: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_V_Word32_bool(vs, vs_3), rt::zeroed!(fast_hash_Opcode).call(*v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_0fa20(
    v: OverflowCheckedBinopOp_Kind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_4b5a3).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_507c4(
    v: OverflowCheckedUnaryOp_Kind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_44397).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5297(v: *const RegisterRepresentation, vs: *const i8) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_const_i8_ptr(vs),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation_i32_u8(
    v: *const RegisterRepresentation,
    vs: i32,
    vs_3: u8,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_u8(vs, vs_3),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0caa(v: RegisterRepresentation, vs: *const LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_LazyDeoptOnThrow(vs),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_248b(
    v: RegisterRepresentation,
    vs: BranchHint,
    vs_3: SelectOp_Implementation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_BranchHint_Implementation(vs, vs_3),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_eadb(
    v: RegisterRepresentation,
    vs: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_b1a8(vs, vs_3),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b665(
    v: *const RegisterRepresentation,
    vs: *const ConvertWordToSmiOrDeoptOp_InputInterpretation,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_8c4b(vs, vs_3),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aefc(
    v: RegisterRepresentation,
    vs: MemoryRepresentation,
    vs_3: MemoryAccessKind,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_2f3a(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ac73(
    v: RegisterRepresentation,
    vs: RegisterRepresentation,
    vs_3: TaggedBitcastOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_RegisterRepresentation_Kind(vs, vs_3),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7192(v: RegisterRepresentation, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_RegisterRepresentation(vs),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation_Kind(
    v: RegisterRepresentation,
    vs: TaggedBitcastOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_Kind_Kind_ref_71_932f7(vs),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation_Type_bool(
    v: RegisterRepresentation,
    vs: *const Type,
    vs_3: bool,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Type_bool(vs, vs_3),
        rt::zeroed!(fast_hash_RegisterRepresentation).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation(v: RegisterRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_RegisterRepresentation).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Mode(v: SameValueOp_Mode) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Mode_8bb88).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Implementation(v: SelectOp_Implementation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Implementation).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_95199(
    v: ShiftOp_Kind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_36111).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_cb22b(v: Simd128BinopOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_e1119).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_u8_Kind_ref_u8_ref_71_fc0d8(
    v: Simd128ExtractLaneOp_Kind,
    vs: u8,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u8(vs), rt::zeroed!(turboshaft_fast_hash_Kind_5bdac).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_LaneKind_u8_i32(
    v: *const Simd128LaneMemoryOp_LaneKind,
    vs: *const u8,
    vs_3: i32,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u8_i32(vs, vs_3), rt::zeroed!(fast_hash_LaneKind).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Mode_Kind_LaneKind_u8_i32(
    v: *const Simd128LaneMemoryOp_Mode,
    vs: *const LoadOp_Kind,
    vs_3: *const Simd128LaneMemoryOp_LaneKind,
    vs_4: *const u8,
    vs_5: i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_Kind_LaneKind_u8_i32(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_Mode_f6373).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_0ec7c(v: Simd128LoadPairDeinterleaveOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_d304e).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_TransformKind_i32_TransformKind_ref_i32_ref_71_9a83d(
    v: *const Simd128LoadTransformOp_TransformKind,
    vs: i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32(vs),
        rt::zeroed!(turboshaft_fast_hash_TransformKind_c418e).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_e9722(v: Simd128ReduceOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_d7f37).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_u8_u8(v: Simd128ReplaceLaneOp_Kind, vs: u8, vs_3: u8) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_u8_u8(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_Kind_07161).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_u8_Kind_ref_u8_ref_71_936c8(
    v: Simd128ReplaceLaneOp_Kind,
    vs: u8,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u8(vs), rt::zeroed!(turboshaft_fast_hash_Kind_07161).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_7739f(v: Simd128ShiftOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_314a1).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_array_u8_16(v: *const Simd128ShuffleOp_Kind, vs: *const array_u8_16) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_array_u8_16(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_b64d3).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_0c4ef(v: Simd128SplatOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_45428).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_4bcc5(v: Simd128TernaryOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_24c75).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_d6e11(v: Simd128TestOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_383e5).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_d06af(v: Simd128UnaryOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_a0696).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_eac90(v: Simd256BinopOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_2afc9).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_TransformKind_i32_TransformKind_ref_i32_ref_71_30e42(
    v: *const Simd256LoadTransformOp_TransformKind,
    vs: i32,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32(vs),
        rt::zeroed!(turboshaft_fast_hash_TransformKind_f5049).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_fae81(v: Simd256ShiftOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_0a474).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_aa605(v: Simd256SplatOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_221c1).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_b39f7(v: Simd256TernaryOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_3f90b).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_aa47e(v: Simd256UnaryOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_07476).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_a1c77(v: Simd256UnpackOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_7a388).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_296dc(v: StringAtOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_c353e).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_e0f1d(v: StringComparisonOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_41ac1).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_LazyDeoptOnThrow_Kind_ref_LazyDeoptOnThrow_ref_71_ceb87(
    v: StringToCaseIntlOp_Kind,
    vs: *const LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_LazyDeoptOnThrow(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_8a6b0).call(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_47f9c(v: StructSetOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_19431).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Case(v: SwitchOp_Case) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), fast_hash_Case::call(&mut rt::zeroed!(fast_hash_Case), v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_TSCallDescriptor_OpEffects(v: *const TSCallDescriptor, vs: OpEffects) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_OpEffects(vs),
        fast_hash_TSCallDescriptor::call(&mut rt::zeroed!(fast_hash_TSCallDescriptor), v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_932f7(v: TaggedBitcastOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_389c0).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_5492(
    v: *const TransitionAndStoreArrayElementOp_Kind,
    vs: *const MaybeHandle_Map,
    vs_3: MaybeHandle_Map,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_MaybeHandle_Map_MaybeHandle_Map(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_Kind_90336).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_InputAssumptions_InputAssumptions_ref_71_aafd5(
    v: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_InputAssumptions_bf838).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_UntaggedKind_InputAssumptions_UntaggedKind_ref_InputAssumptions_ref_71_c6fda(
    v: TruncateJSPrimitiveToUntaggedOp_UntaggedKind,
    vs: TruncateJSPrimitiveToUntaggedOp_InputAssumptions,
) -> usize {
    fast_hash_combine_usize_usize(
        turboshaft_fast_hash_combine_InputAssumptions_InputAssumptions_ref_71_aafd5(vs),
        rt::zeroed!(turboshaft_fast_hash_UntaggedKind_98589).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_681c(
    v: TryChangeOp_Kind,
    vs: FloatRepresentation,
    vs_3: WordRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_9faa(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_Kind_5dbdc).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Type_bool(v: *const Type, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_Type).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_V_Word32_bool(v: V_Word32, vs: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_V_Word32).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_5246d(v: Word32PairBinopOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_e8668).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_499a1(v: Word64AddSub128BinopOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_9667f).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_Kind_ref_71_b7f29(v: Word64MulWideOp_Kind) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_Kind_5c832).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_c5ef(
    v: *const WordBinopDeoptOnOverflowOp_Kind,
    vs: *const WordRepresentation,
    vs_3: *const FeedbackSource,
    vs_4: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_7abd(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_Kind_7b21c).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_a64f3(
    v: WordBinopOp_Kind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_557e9).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7abd(
    v: *const WordRepresentation,
    vs: *const FeedbackSource,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_FeedbackSource_b604(vs, vs_3),
        rt::zeroed!(fast_hash_WordRepresentation).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_WordRepresentation(v: WordRepresentation) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_WordRepresentation).call(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Kind_WordRepresentation_Kind_ref_WordRepresentation_ref_71_7994a(
    v: WordUnaryOp_Kind,
    vs: WordRepresentation,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_Kind_48b7f).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_NodeType(v: NodeType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_NodeType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_5b9a(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_3: bool,
    vs_4: CheckForNull,
    vs_5: *const optional_AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_bool_9975(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_ModuleTypeIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_c568(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_3: CheckForNull,
    vs_4: *const optional_AtomicMemoryOrder,
    vs_5: WriteBarrierKind,
    vs_6: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_CheckForNull_7ab3(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(fast_hash_ModuleTypeIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_086d(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_3: CheckForNull,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_i32_CheckForNull_e7c1(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_ModuleTypeIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_u8_bool(v: ModuleTypeIndex, vs: u8, vs_3: bool) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_u8_bool(vs, vs_3), rt::zeroed!(fast_hash_ModuleTypeIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex(v: ModuleTypeIndex) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ModuleTypeIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType_b9c8(
    v: ValueType,
    vs: *const SharedFlag,
    vs_3: *const optional_AtomicMemoryOrder,
    vs_4: WriteBarrierKind,
    vs_5: ArraySetOp_Kind,
) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_SharedFlag_0379(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_ValueType).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType_f751(v: ValueType, vs: *const SharedFlag, vs_3: AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize_usize(
        fast_hash_combine_SharedFlag_AtomicMemoryOrder(vs, vs_3),
        rt::zeroed!(fast_hash_ValueType).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType_TrapId(v: ValueType, vs: TrapId) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine_TrapId(vs), rt::zeroed!(fast_hash_ValueType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType(v: ValueType) -> usize {
    fast_hash_combine_usize_usize(fast_hash_combine(), rt::zeroed!(fast_hash_ValueType).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_range_const_OpIndex_ptr(mut first: *const OpIndex, last: *const OpIndex) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_usize_OpIndex(acc, *first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range___wrap_iter_const_u8_ptr(
    mut first: __wrap_iter_const_u8_ptr,
    last: __wrap_iter_const_u8_ptr,
) -> usize {
    let mut acc: usize = 0;
    while !op_eq___wrap_iter_const_u8_ptr_ref(first, last) {
        acc = fast_hash_combine_usize_u8(acc, *first.op_deref());
        __wrap_iter_const_u8_ptr::op_inc(&raw mut first);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_EffectHandler_ptr(mut first: *mut EffectHandler, last: *mut EffectHandler) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_usize_EffectHandler(acc, first);
        first = first.add(1);
    }
    acc
}

#[inline(always)]
pub unsafe fn fast_hash_range_Case_ptr(mut first: *mut SwitchOp_Case, last: *mut SwitchOp_Case) -> usize {
    let mut acc: usize = 0;
    while first != last {
        acc = fast_hash_combine_usize_Case(&raw const acc, *first);
        first = first.add(1);
    }
    acc
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Vector_const_OpIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Vector_EffectHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Vector_Case {
    pub _empty: u8,
}

impl fast_hash_Vector_const_OpIndex {
    #[inline(always)]
    pub unsafe fn call(self, v: Vector_const_OpIndex) -> usize { fast_hash_range_const_OpIndex_ptr(v.begin(), v.end()) }
}

impl fast_hash_Vector_EffectHandler {
    #[inline(always)]
    pub unsafe fn call(self, v: Vector_EffectHandler) -> usize { fast_hash_range_EffectHandler_ptr(v.begin(), v.end()) }
}

impl fast_hash_Vector_Case {
    #[inline(always)]
    pub unsafe fn call(self, v: Vector_Case) -> usize { fast_hash_range_Case_ptr(v.begin(), v.end()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Handle_FeedbackCell {
    pub _empty: u8,
}

impl fast_hash_Handle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn call(self, v: Handle_FeedbackCell) -> usize { rt::zeroed!(fast_hash_usize).call(v.base.address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_MaybeHandle_Map {
    pub _empty: u8,
}

impl fast_hash_MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn call(self, v: MaybeHandle_Map) -> usize { rt::zeroed!(fast_hash_usize).call(v.base.address()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_array_u8_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_array_u8_32 {
    pub _empty: u8,
}

impl fast_hash_array_u8_16 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const array_u8_16) -> usize {
        fast_hash_range___wrap_iter_const_u8_ptr(array_u8_16::begin_const(v), array_u8_16::end_const(v))
    }
}

impl fast_hash_array_u8_32 {
    #[inline(always)]
    pub unsafe fn call(self, v: *const array_u8_32) -> usize {
        fast_hash_range___wrap_iter_const_u8_ptr(array_u8_32::begin_const(v), array_u8_32::end(v))
    }
}
