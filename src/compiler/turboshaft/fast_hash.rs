// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/fast-hash.h

use crate::include::v8_internal::TagRange;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_092f5, __Cr_integer_sequence_67d9b, __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_9525d,
    __Cr_integer_sequence_b4991, __Cr_integer_sequence_b668b, integer_sequence_usize_0,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::tuple::{
    __Cr_get_T_1094_2d401, __Cr_get_tuple_Kind_FloatRepresentation_ref_1094_8a647,
    __Cr_get_tuple_Kind_FloatRepresentation_ref_1094_bbfff, __Cr_get_tuple_Kind_Kind_ref_1094_5c3b7,
    __Cr_get_tuple_Kind_Kind_ref_1094_82bab, __Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1094_2e8b7,
    __Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1094_c7cdb, __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_bc3b3,
    __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_d1ff1, __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_f604d,
    __Cr_get_tuple_Kind_WordRepresentation_ref_1094_18307, __Cr_get_tuple_Kind_WordRepresentation_ref_1094_da9d5,
    __Cr_get_tuple_Kind_i32_ref_1094_7adef, __Cr_get_tuple_Kind_i32_ref_1094_ca7c3,
    __Cr_get_tuple_Kind_u8_ref_1094_cc069, __Cr_get_tuple_Kind_u8_ref_1094_ed567,
    __Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1094_90cd7,
    __Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1094_b5deb, __Cr_tuple_39ed7, __Cr_tuple_Kind_Kind_86261,
    __Cr_tuple_Kind_Kind_a4ecc, __Cr_tuple_ae173, tuple_01ab, tuple_0317, tuple_28dc, tuple_3f4e, tuple_71b1,
    tuple_919a, tuple_AllocationType_c697, tuple_BinOp_5d39, tuple_BinOp_ValueType_f902, tuple_BinOp_b903,
    tuple_Block_ptr_3aa7, tuple_Block_ptr_Block_ptr_BranchHint, tuple_Block_ptr_bool, tuple_CheckForNull_SharedFlag,
    tuple_Conversion_LazyDeoptOnThrow, tuple_CreateArgumentsType_i32, tuple_JSPrimitiveKind_240d,
    tuple_JSPrimitiveKind_FeedbackSource, tuple_JSPrimitiveKind_e58c, tuple_Kind_2c52, tuple_Kind_3350,
    tuple_Kind_587f, tuple_Kind_5b85, tuple_Kind_AllocationType, tuple_Kind_Assumption_ca6c,
    tuple_Kind_FloatRepresentation, tuple_Kind_InputAssumptions, tuple_Kind_LazyDeoptOnThrow,
    tuple_Kind_RegisterRepresentation, tuple_Kind_TransformKind_i32, tuple_Kind_TrustedPointerTagRange_i32,
    tuple_Kind_WordRepresentation, tuple_Kind_array_u8_16, tuple_Kind_b784, tuple_Kind_d70f, tuple_Kind_i32,
    tuple_Kind_u8, tuple_Kind_u8_u8, tuple_LazyDeoptOnThrow, tuple_Mode_Kind_LaneKind_u8_i32, tuple_NameRef_98d9,
    tuple_NumericKind_FloatRepresentation, tuple_OpEffects_bool, tuple_RegisterRepresentation_Type_bool,
    tuple_SharedFlag_bool, tuple_UntaggedKind_InputAssumptions, tuple_ValueType_TrapId, tuple_ValueType_e5b7,
    tuple_Vector_Case_Block_ptr_BranchHint, tuple_a1a0, tuple_bool_TrapId, tuple_c060, tuple_d707, tuple_dd07,
    tuple_fbcc, tuple_i32_5ef2, tuple_i32_i32_bool, tuple_u16_RegisterRepresentation, tuple_usize_NameRef_d430,
};
use crate::opaque::{LazyDeoptOnThrowTag, SharedFlagTag};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{hash, hash_CheckBoundsFlags, hash_Flags_Flag_u32, hash_V_Word32};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::atomic_memory_order::AtomicMemoryOrder;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::TrapId;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::globals::{CheckForMinusZeroMode, MemoryAccessKind};
use crate::src::compiler::heap_refs::{MapRef, NameRef, WeakHomomorphicFixedArrayRef};
use crate::src::compiler::linkage::CallDescriptor_Kind;
use crate::src::compiler::simplified_operator::{ElementsTransition, ElementsTransitionWithMultipleSources};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    BlockIndex, OpIndex, V, WordWithBits, fast_hash_BlockIndex, fast_hash_OpIndex,
};
use crate::src::compiler::turboshaft::operations::{
    ArraySetOp_Kind, AtomicRMWOp_BinOp, ChangeOp_Assumption, ChangeOp_Kind,
    ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind, ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    ConvertOp_Kind, ConvertUntaggedToJSPrimitiveOp_InputInterpretation, ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    ConvertWordToSmiOrDeoptOp_InputInterpretation, EffectHandler, FastApiCallParameters, LoadOp_Kind, OpEffects,
    Opcode, Simd128LaneMemoryOp_LaneKind, Simd128LaneMemoryOp_Mode, Simd128LoadPairDeinterleaveOp_Kind,
    Simd128ReplaceLaneOp_Kind, Simd128ShuffleOp_Kind, StructSetOp_Kind, SwitchOp_Case, TSCallDescriptor,
    TaggedBitcastOp_Kind, TransitionAndStoreArrayElementOp_Kind, TryChangeOp_Kind, WordBinopDeoptOnOverflowOp_Kind,
    fast_hash_Case, fast_hash_EffectHandler, fast_hash_TSCallDescriptor,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, RegisterRepresentation, WordRepresentation,
};
use crate::src::compiler::turboshaft::types::{Type, fast_hash_Type};
use crate::src::compiler::wasm_compiler_definitions::{CheckForNull, WasmTypeCheckConfig};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::lib::__utility::integer_sequence::{
    integer_sequence_usize_0_1_2_3_4_5, integer_sequence_usize_0_1_2_3_4_5_6_7,
};
use crate::src::copies::lib::tuple::{
    get_0_07b0, get_0_326d, get_0_44dc, get_0_466e, get_0_6155, get_0_6bef, get_0_6d15, get_0_6fcf, get_0_84ef,
    get_0_AllocationType_3bb9, get_0_BinOp_09d5, get_0_BinOp_9090, get_0_BinOp_df3b, get_0_Block_ptr_2738,
    get_0_Block_ptr_Block_ptr_BranchHint_1094, get_0_Block_ptr_bool_1094, get_0_CheckForNull_SharedFlag,
    get_0_Conversion_LazyDeoptOnThrow_1094, get_0_CreateArgumentsType_i32_1094,
    get_0_JSPrimitiveKind_FeedbackSource_1094, get_0_Kind_0fec, get_0_Kind_361a, get_0_Kind_71c8, get_0_Kind_835b,
    get_0_Kind_AllocationType_1094, get_0_Kind_InputAssumptions_1094, get_0_Kind_RegisterRepresentation_1094,
    get_0_Kind_ae92, get_0_Kind_array_u8_16_1094, get_0_Kind_c91d, get_0_Kind_e405, get_0_Kind_e9a5,
    get_0_Kind_u8_u8_1094, get_0_Mode_Kind_LaneKind_u8_i32_1094, get_0_NameRef_d128, get_0_NumericKind_d096,
    get_0_OpEffects_bool, get_0_SharedFlag_bool_1094, get_0_ValueType_TrapId, get_0_ValueType_e6aa,
    get_0_Vector_Case_7d0f, get_0_b177, get_0_bool_TrapId, get_0_c727, get_0_dc54, get_0_de85, get_0_ea36,
    get_0_i32_b11c, get_0_i32_i32_bool_1094, get_0_u16_RegisterRepresentation_1094, get_0_usize_NameRef_6f16,
    get_1_08fb, get_1_1a04, get_1_262f, get_1_5f99, get_1_702b, get_1_8777, get_1_8fe3, get_1_9c24,
    get_1_AllocationType_5131, get_1_BinOp_8d76, get_1_BinOp_c06d, get_1_BinOp_c2c1, get_1_Block_ptr_93c3,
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
    get_7_Kind_d8fe,
};
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object_Conversion;
use crate::src::roots::roots::RootIndex;
use crate::src::sandbox::code_entrypoint_tag::CodeEntrypointTag;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{ModuleTypeIndex, ValueType};
use crate::src::zone::zone_compact_set::ZoneCompactSet;

// fast_hash_combine() / fast_hash_value() produce a bad but very fast to
// compute hash, intended for hash-tables and only usable for data that is
// sufficiently random already and has high variance in their low bits.

#[inline(always)]
pub unsafe fn fast_hash_combine() -> usize { 0 }

#[inline(always)]
pub unsafe fn fast_hash_combine_usize(acc: usize, value: usize) -> usize {
    17usize.wrapping_mul(acc).wrapping_add(value)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_0e7e9<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type fast_hash_Flags_Flag_u32 = turboshaft_fast_hash_0e7e9<Flags<u32, u32>>;

pub type fast_hash_CheckMapsFlags = turboshaft_fast_hash_0e7e9<Flags<u8, u8>>;

pub type fast_hash_SharedFlag = turboshaft_fast_hash_0e7e9<StrongAlias<SharedFlagTag, bool>>;

pub type fast_hash_LazyDeoptOnThrow = turboshaft_fast_hash_0e7e9<StrongAlias<LazyDeoptOnThrowTag, bool>>;

pub type fast_hash_V_Word32 = turboshaft_fast_hash_0e7e9<V<WordWithBits<32>>>;

impl turboshaft_fast_hash_0e7e9<bool> {
    #[inline]
    pub unsafe fn call_bool_ref(self, v: bool) -> usize { rt::zeroed!(hash<bool>).call_bool_ref(v) }

    #[inline]
    pub unsafe fn call_CheckForNull_ref(self, v: CheckForNull) -> usize { v as usize }

    #[inline]
    pub unsafe fn turboshaft_call_Kind_ref_const_ab0b1(self, v: ArraySetOp_Kind) -> usize { v as usize }

    #[inline]
    pub unsafe fn call_Mode_ref(self, v: Simd128LaneMemoryOp_Mode) -> usize { v as usize }
}

impl<T: Copy> turboshaft_fast_hash_0e7e9<*const T> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_c0fcb(self, v: *const T) -> usize {
        rt::zeroed::<hash<*const T>>().base_call_T_const_3fd89(v)
    }
}

impl turboshaft_fast_hash_0e7e9<i32> {
    #[inline]
    pub unsafe fn call_i32_ref(self, v: i32) -> usize { rt::zeroed!(hash<i32>).call_i32_ref(v) }
}

impl turboshaft_fast_hash_0e7e9<u8> {
    #[inline]
    pub unsafe fn call_u8_ref(self, v: u8) -> usize { rt::zeroed!(hash<u8>).call_u8_ref(v) }
}

impl turboshaft_fast_hash_0e7e9<u32> {
    #[inline]
    pub unsafe fn call_u32_ref(self, v: u32) -> usize { rt::zeroed!(hash<u32>).call_u32_ref(v) }
}

impl turboshaft_fast_hash_0e7e9<usize> {
    #[inline]
    pub unsafe fn call_usize_ref(self, v: usize) -> usize { rt::zeroed!(hash<usize>).call_usize_ref(v) }

    #[inline]
    pub unsafe fn call_CodeEntrypointTag_ref(self, v: CodeEntrypointTag) -> usize { v }
}

impl turboshaft_fast_hash_0e7e9<u16> {
    #[inline]
    pub unsafe fn call_u16_ref(self, v: u16) -> usize { rt::zeroed!(hash<u16>).call_u16_ref(v) }
}

impl fast_hash_Flags_Flag_u32 {
    #[inline]
    pub unsafe fn call_Flags_Flag_u32_ref(self, v: Flags<u32, u32>) -> usize {
        rt::zeroed!(hash_Flags_Flag_u32).call_Flags_Flag_u32_ref(v)
    }
}

impl fast_hash_CheckMapsFlags {
    #[inline]
    pub unsafe fn call_CheckMapsFlags_ref(self, v: Flags<u8, u8>) -> usize {
        rt::zeroed!(hash_CheckBoundsFlags).base_call_T_const_0829b(v)
    }
}

impl<T: Copy> turboshaft_fast_hash_0e7e9<StrongAlias<T, bool>> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_a120b(self, v: *const StrongAlias<T, bool>) -> usize {
        rt::zeroed::<hash<StrongAlias<T, bool>>>().base_call_T_const_b084d(v)
    }
}

impl turboshaft_fast_hash_0e7e9<u8> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_820f9(self, v: u8) -> usize { v as usize }
}

impl turboshaft_fast_hash_0e7e9<BytecodeOffset> {
    #[inline]
    pub unsafe fn call_BytecodeOffset_ref(self, v: BytecodeOffset) -> usize {
        rt::zeroed!(hash<BytecodeOffset>).call_BytecodeOffset_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<u32> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_b6171(self, v: u32) -> usize { v as usize }
}

impl turboshaft_fast_hash_0e7e9<i32> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_e6855(self, v: i32) -> usize { v as usize }
}

impl turboshaft_fast_hash_0e7e9<u16> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_498d9(self, v: u16) -> usize { v as usize }
}

impl turboshaft_fast_hash_0e7e9<TagRange> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_cfe97(self, v: TagRange) -> usize {
        rt::zeroed!(hash<TagRange>).base_call_T_const_11a49(v)
    }
}

impl turboshaft_fast_hash_0e7e9<ZoneCompactSet<MapRef>> {
    #[inline]
    pub unsafe fn call_ZoneCompactSet_MapRef_ref(self, v: ZoneCompactSet<MapRef>) -> usize {
        rt::zeroed!(hash<ZoneCompactSet<MapRef>>).call_ZoneCompactSet_MapRef_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<ElementsTransition> {
    #[inline]
    pub unsafe fn call_ElementsTransition_ref(self, v: *const ElementsTransition) -> usize {
        rt::zeroed!(hash<ElementsTransition>).call_ElementsTransition_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<ElementsTransitionWithMultipleSources> {
    #[inline]
    pub unsafe fn call_ElementsTransitionWithMultipleSources_ref(
        self,
        v: *const ElementsTransitionWithMultipleSources,
    ) -> usize {
        rt::zeroed!(hash<ElementsTransitionWithMultipleSources>).call_ElementsTransitionWithMultipleSources_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<FeedbackSource> {
    #[inline]
    pub unsafe fn call_FeedbackSource_ref(self, v: *const FeedbackSource) -> usize {
        rt::zeroed!(hash<FeedbackSource>).call_FeedbackSource_ref(v)
    }
}

impl<T: Copy> turboshaft_fast_hash_0e7e9<T> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_dffb1(self, v: *const T) -> usize {
        rt::zeroed::<hash<T>>().base_call_T_const_21f4f(v)
    }
}

impl turboshaft_fast_hash_0e7e9<WasmTypeCheckConfig> {
    #[inline]
    pub unsafe fn call_WasmTypeCheckConfig_ref(self, v: *const WasmTypeCheckConfig) -> usize {
        rt::zeroed!(hash<WasmTypeCheckConfig>).call_WasmTypeCheckConfig_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<*mut Block> {
    #[inline]
    pub unsafe fn call_Block_ptr_ref(self, v: *mut Block) -> usize {
        rt::zeroed!(hash<*mut Block>).base_call_T_const_2e019(v)
    }
}

impl turboshaft_fast_hash_0e7e9<FloatRepresentation> {
    #[inline]
    pub unsafe fn call_FloatRepresentation_ref(self, v: FloatRepresentation) -> usize {
        rt::zeroed!(hash<FloatRepresentation>).call_FloatRepresentation_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<LoadOp_Kind> {
    #[inline]
    pub unsafe fn turboshaft_call_Kind_ref_const_0bab7(self, v: LoadOp_Kind) -> usize {
        rt::zeroed!(hash<LoadOp_Kind>).call_Kind_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<MemoryRepresentation> {
    #[inline]
    pub unsafe fn call_MemoryRepresentation_ref(self, v: MemoryRepresentation) -> usize {
        rt::zeroed!(hash<MemoryRepresentation>).call_MemoryRepresentation_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<OpEffects> {
    #[inline]
    pub unsafe fn call_OpEffects_ref(self, v: OpEffects) -> usize { rt::zeroed!(hash<OpEffects>).call_OpEffects_ref(v) }
}

impl turboshaft_fast_hash_0e7e9<RegisterRepresentation> {
    #[inline]
    pub unsafe fn call_RegisterRepresentation_ref(self, v: RegisterRepresentation) -> usize {
        rt::zeroed!(hash<RegisterRepresentation>).call_RegisterRepresentation_ref(v)
    }
}

impl fast_hash_V_Word32 {
    #[inline]
    pub unsafe fn call_V_Word32_ref(self, v: V<WordWithBits<32>>) -> usize {
        rt::zeroed!(hash_V_Word32).call_V_Word32_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<WordRepresentation> {
    #[inline]
    pub unsafe fn call_WordRepresentation_ref(self, v: WordRepresentation) -> usize {
        rt::zeroed!(hash<WordRepresentation>).call_WordRepresentation_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<ModuleTypeIndex> {
    #[inline]
    pub unsafe fn call_ModuleTypeIndex_ref(self, v: ModuleTypeIndex) -> usize {
        rt::zeroed!(hash<ModuleTypeIndex>).call_ModuleTypeIndex_ref(v)
    }
}

impl turboshaft_fast_hash_0e7e9<ValueType> {
    #[inline]
    pub unsafe fn call_ValueType_ref(self, v: ValueType) -> usize { rt::zeroed!(hash<ValueType>).call_ValueType_ref(v) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_optional_AtomicMemoryOrder {
    pub _empty: u8,
}

impl fast_hash_optional_AtomicMemoryOrder {
    #[inline]
    pub unsafe fn call(self, v: *const __Cr_optional_15d95<u8>) -> usize {
        if (*v).base.base.base.base.base.__Cr_has_value_const_bef97() {
            (rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>)
                .turboshaft_call_T_const_820f9(*__Cr_optional_15d95::<u8>::__Cr_op_deref_const_d5249(v))
                << 1)
                .wrapping_add(1)
        } else {
            0
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_fb89b<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type fast_hash_tuple_Handle_FeedbackCell = turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<Handle<FeedbackCell>>>;

pub type fast_hash_tuple_ZoneCompactSet_MapRef = turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ZoneCompactSet<MapRef>>>;

impl turboshaft_fast_hash_fb89b<__Cr_tuple_ae173> {
    #[inline]
    pub unsafe fn call_tuple_ref(self, v: __Cr_tuple_ae173) -> usize {
        self.impl__tuple_ref(v, rt::zeroed!(__Cr_integer_sequence_b4991<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_ref(self, v: __Cr_tuple_ae173, p2: __Cr_integer_sequence_b4991<usize>) -> usize {
        fast_hash_combine()
    }
}

impl turboshaft_fast_hash_fb89b<tuple_bool_TrapId> {
    #[inline]
    pub unsafe fn call_tuple_bool_TrapId_ref(self, v: *const tuple_bool_TrapId) -> usize {
        self.impl__0_1_tuple_bool_TrapId_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_bool_TrapId_ref(
        self,
        v: *const tuple_bool_TrapId,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_bool_TrapId(*get_0_bool_TrapId(v), *get_1_bool_TrapId(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<bool>> {
    #[inline]
    pub unsafe fn call_tuple_bool_ref(self, v: *const __Cr_tuple_39ed7<bool>) -> usize {
        self.impl__0_tuple_bool_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_bool_ref(
        self,
        v: *const __Cr_tuple_39ed7<bool>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_bool(*__Cr_get_T_1094_2d401::<bool>(v))
    }
}

impl<T: Copy> turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<*const T>> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_e8377(self, v: *const __Cr_tuple_39ed7<*const T>) -> usize {
        self.turboshaft_impl__T_integer_sequence_usize_0_const_64_6a415(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn turboshaft_impl__T_integer_sequence_usize_0_const_64_6a415(
        self,
        v: *const __Cr_tuple_39ed7<*const T>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        turboshaft_fast_hash_combine_T_71_668eb::<T>(*__Cr_get_T_1094_2d401::<*const T>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_919a> {
    #[inline]
    pub unsafe fn call_tuple_919a_ref(self, v: *const tuple_919a) -> usize {
        self.impl__0_1_2_tuple_919a_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_919a_ref(
        self,
        v: *const tuple_919a,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_50fc(*get_0_44dc(v), *get_1_5f99(v), get_2_b143(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_0317> {
    #[inline]
    pub unsafe fn call_tuple_0317_ref(self, v: *const tuple_0317) -> usize {
        self.impl__0_1(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1(self, v: *const tuple_0317, p2: __Cr_integer_sequence_9525d<usize>) -> usize {
        fast_hash_combine_f8e1(*get_0_dc54(v), *get_1_db98(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_c060> {
    #[inline]
    pub unsafe fn call_tuple_c060_ref(self, v: *const tuple_c060) -> usize {
        self.impl__0_1_2_3(v, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3(self, v: *const tuple_c060, p2: __Cr_integer_sequence_6d1a1<usize>) -> usize {
        fast_hash_combine_a3ad(*get_0_84ef(v), *get_1_9c24(v), get_2_2960(v), get_3_9c36(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_3f4e> {
    #[inline]
    pub unsafe fn call_tuple_3f4e_ref(self, v: *const tuple_3f4e) -> usize {
        self.impl__0_1_2_3_4_5(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
    }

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

impl turboshaft_fast_hash_fb89b<tuple_a1a0> {
    #[inline]
    pub unsafe fn call_tuple_a1a0_ref(self, v: *const tuple_a1a0) -> usize {
        self.impl__0_1_2_3_4_5_6(v, rt::zeroed!(__Cr_integer_sequence_67d9b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_5_6(self, v: *const tuple_a1a0, p2: __Cr_integer_sequence_67d9b<usize>) -> usize {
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

impl turboshaft_fast_hash_fb89b<tuple_d707> {
    #[inline]
    pub unsafe fn call_tuple_d707_ref(self, v: *const tuple_d707) -> usize {
        self.impl__0_1_tuple_d707_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_d707_ref(
        self,
        v: *const tuple_d707,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_7fcf(*get_0_ea36(v), *get_1_bbca(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_i32_i32_bool> {
    #[inline]
    pub unsafe fn call_tuple_i32_i32_bool_ref(self, v: *const tuple_i32_i32_bool) -> usize {
        self.impl__0_1_2_tuple_i32_i32_bool_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_i32_i32_bool_ref(
        self,
        v: *const tuple_i32_i32_bool,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_i32_i32_bool(
            get_0_i32_i32_bool_1094(v),
            *get_1_i32_i32_bool_1094(v),
            *get_2_i32_i32_bool_1094(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_i32_5ef2> {
    #[inline]
    pub unsafe fn call_tuple_i32_5ef2_ref(self, v: *const tuple_i32_5ef2) -> usize {
        self.impl__0_1_2_tuple_i32_5ef2_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_i32_5ef2_ref(
        self,
        v: *const tuple_i32_5ef2,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_i32_5754(get_0_i32_b11c(v), get_1_i32_e4fa(v), *get_2_i32_746a(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<i32>> {
    #[inline]
    pub unsafe fn call_tuple_i32_ref(self, v: *const __Cr_tuple_39ed7<i32>) -> usize {
        self.impl__0_tuple_i32_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline]
    pub unsafe fn call_tuple_TrapId_ref(self, v: *const __Cr_tuple_39ed7<i32>) -> usize {
        self.impl__0_tuple_TrapId_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_i32_ref(self, v: *const __Cr_tuple_39ed7<i32>, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_i32(*__Cr_get_T_1094_2d401::<i32>(v))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_TrapId_ref(
        self,
        v: *const __Cr_tuple_39ed7<i32>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_TrapId(*__Cr_get_T_1094_2d401::<TrapId>(v))
    }
}

impl<const N: usize> turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<__Cr_array_b7f31<u8, N>>> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_c9d3d(self, v: *const __Cr_tuple_39ed7<__Cr_array_b7f31<u8, N>>) -> usize {
        self.turboshaft_impl__T_integer_sequence_usize_0_const_64_41621(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn turboshaft_impl__T_integer_sequence_usize_0_const_64_41621(
        self,
        v: *const __Cr_tuple_39ed7<__Cr_array_b7f31<u8, N>>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        turboshaft_fast_hash_combine_T_71_7c6d7::<N>(__Cr_get_T_1094_2d401::<__Cr_array_b7f31<u8, N>>(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u8>> {
    #[inline]
    pub unsafe fn call_tuple_u8_ref(self, v: *const __Cr_tuple_39ed7<u8>) -> usize {
        self.impl__0(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0(self, v: *const __Cr_tuple_39ed7<u8>, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_u8(*__Cr_get_T_1094_2d401::<u8>(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u32>> {
    #[inline]
    pub unsafe fn call_tuple_u32_ref(self, v: *const __Cr_tuple_39ed7<u32>) -> usize {
        self.impl__0_tuple_u32_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_u32_ref(self, v: *const __Cr_tuple_39ed7<u32>, p2: integer_sequence_usize_0) -> usize {
        fast_hash_combine_u32(*__Cr_get_T_1094_2d401::<u32>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_usize_NameRef_d430> {
    #[inline]
    pub unsafe fn call_tuple_usize_NameRef_d430_ref(self, v: *const tuple_usize_NameRef_d430) -> usize {
        self.impl__0_1_2_3_4_tuple_usize_NameRef_d430_ref(v, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_tuple_usize_NameRef_d430_ref(
        self,
        v: *const tuple_usize_NameRef_d430,
        p2: __Cr_integer_sequence_092f5<usize>,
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

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<usize>> {
    #[inline]
    pub unsafe fn call_tuple_usize_ref(self, v: *const __Cr_tuple_39ed7<usize>) -> usize {
        self.impl__0_tuple_usize_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_usize_ref(
        self,
        v: *const __Cr_tuple_39ed7<usize>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        *__Cr_get_T_1094_2d401::<usize>(v)
    }
}

impl turboshaft_fast_hash_fb89b<tuple_u16_RegisterRepresentation> {
    #[inline]
    pub unsafe fn call_tuple_u16_RegisterRepresentation_ref(self, v: *const tuple_u16_RegisterRepresentation) -> usize {
        self.impl__0_1_tuple_u16_RegisterRepresentation_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_u16_RegisterRepresentation_ref(
        self,
        v: *const tuple_u16_RegisterRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_u16_RegisterRepresentation(
            *get_0_u16_RegisterRepresentation_1094(v),
            *get_1_u16_RegisterRepresentation_1094(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_SharedFlag_bool> {
    #[inline]
    pub unsafe fn call_tuple_SharedFlag_bool_ref(self, v: *const tuple_SharedFlag_bool) -> usize {
        self.impl__0_1_tuple_SharedFlag_bool_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_SharedFlag_bool_ref(
        self,
        v: *const tuple_SharedFlag_bool,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_SharedFlag_bool(get_0_SharedFlag_bool_1094(v), *get_1_SharedFlag_bool_1094(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_LazyDeoptOnThrow> {
    #[inline]
    pub unsafe fn call_tuple_LazyDeoptOnThrow_ref(self, v: *const tuple_LazyDeoptOnThrow) -> usize {
        self.impl__0_tuple_LazyDeoptOnThrow_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_LazyDeoptOnThrow_ref(
        self,
        v: *const tuple_LazyDeoptOnThrow,
        p2: integer_sequence_usize_0,
    ) -> usize {
        turboshaft_fast_hash_combine_T_71_8109b::<LazyDeoptOnThrowTag>(__Cr_get_T_1094_2d401::<
            StrongAlias<LazyDeoptOnThrowTag, bool>,
        >(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Vector_Case_Block_ptr_BranchHint> {
    #[inline]
    pub unsafe fn call_tuple_Vector_Case_Block_ptr_BranchHint_ref(
        self,
        v: *const tuple_Vector_Case_Block_ptr_BranchHint,
    ) -> usize {
        self.impl__0_1_2_tuple_Vector_Case_Block_ptr_BranchHint_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Vector_Case_Block_ptr_BranchHint_ref(
        self,
        v: *const tuple_Vector_Case_Block_ptr_BranchHint,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Vector_Case_Block_ptr_BranchHint(
            get_0_Vector_Case_7d0f(v),
            *get_1_Vector_Case_e207(v),
            *get_2_Vector_Case_6247(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u8>> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_32345(self, v: *const __Cr_tuple_39ed7<u8>) -> usize {
        self.turboshaft_impl__T_integer_sequence_usize_0_const_64_1d867(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn turboshaft_impl__T_integer_sequence_usize_0_const_64_1d867(
        self,
        v: *const __Cr_tuple_39ed7<u8>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        turboshaft_fast_hash_combine_T_71_efc47(*__Cr_get_T_1094_2d401::<u8>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_AllocationType_c697> {
    #[inline]
    pub unsafe fn call_tuple_AllocationType_c697_ref(self, v: *const tuple_AllocationType_c697) -> usize {
        self.impl__0_1_tuple_AllocationType_c697_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_AllocationType_c697_ref(
        self,
        v: *const tuple_AllocationType_c697,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_T_71(*get_0_AllocationType_3bb9(v), *get_1_AllocationType_5131(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u32>> {
    #[inline]
    pub unsafe fn turboshaft_call_T_const_c0faf(self, v: *const __Cr_tuple_39ed7<u32>) -> usize {
        self.turboshaft_impl__T_integer_sequence_usize_0_const_64_8a2c1(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn turboshaft_impl__T_integer_sequence_usize_0_const_64_8a2c1(
        self,
        v: *const __Cr_tuple_39ed7<u32>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        turboshaft_fast_hash_combine_T_71_8402d(*__Cr_get_T_1094_2d401::<u32>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_CreateArgumentsType_i32> {
    #[inline]
    pub unsafe fn call_tuple_CreateArgumentsType_i32_ref(self, v: *const tuple_CreateArgumentsType_i32) -> usize {
        self.impl__0_1_tuple_CreateArgumentsType_i32_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_CreateArgumentsType_i32_ref(
        self,
        v: *const tuple_CreateArgumentsType_i32,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_i32_ref_71(get_0_CreateArgumentsType_i32_1094(v), *get_1_CreateArgumentsType_i32_1094(v))
    }
}

impl fast_hash_tuple_Handle_FeedbackCell {
    #[inline]
    pub unsafe fn call_tuple_Handle_FeedbackCell_ref(self, v: *const __Cr_tuple_39ed7<Handle<FeedbackCell>>) -> usize {
        self.impl__0_tuple_Handle_FeedbackCell_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_Handle_FeedbackCell_ref(
        self,
        v: *const __Cr_tuple_39ed7<Handle<FeedbackCell>>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_Handle_FeedbackCell(*__Cr_get_T_1094_2d401::<Handle<FeedbackCell>>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Conversion_LazyDeoptOnThrow> {
    #[inline]
    pub unsafe fn call_tuple_Conversion_LazyDeoptOnThrow_ref(
        self,
        v: *const tuple_Conversion_LazyDeoptOnThrow,
    ) -> usize {
        self.impl__0_1_tuple_Conversion_LazyDeoptOnThrow_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_Conversion_LazyDeoptOnThrow_ref(
        self,
        v: *const tuple_Conversion_LazyDeoptOnThrow,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_Conversion_LazyDeoptOnThrow(
            *get_0_Conversion_LazyDeoptOnThrow_1094(v),
            get_1_Conversion_LazyDeoptOnThrow_1094(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u16>> {
    #[inline]
    pub unsafe fn call_tuple_RootIndex_ref(self, v: *const __Cr_tuple_39ed7<u16>) -> usize {
        self.impl__0_tuple_RootIndex_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_RootIndex_ref(
        self,
        v: *const __Cr_tuple_39ed7<u16>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        turboshaft_fast_hash_combine_T_71_48689(*__Cr_get_T_1094_2d401::<RootIndex>(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<TagRange>> {
    #[inline]
    pub unsafe fn call_tuple_ExternalPointerTagRange_ref(self, v: *const __Cr_tuple_39ed7<TagRange>) -> usize {
        self.impl__0_tuple_ExternalPointerTagRange_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_ExternalPointerTagRange_ref(
        self,
        v: *const __Cr_tuple_39ed7<TagRange>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_ExternalPointerTagRange(*__Cr_get_T_1094_2d401::<TagRange>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_28dc> {
    #[inline]
    pub unsafe fn call_tuple_28dc_ref(self, v: *const tuple_28dc) -> usize {
        self.impl__0_1_2_tuple_28dc_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_28dc_ref(
        self,
        v: *const tuple_28dc,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_38ec(get_0_326d(v), get_1_cffb(v), get_2_3636(v))
    }
}

impl fast_hash_tuple_ZoneCompactSet_MapRef {
    #[inline]
    pub unsafe fn call_tuple_ZoneCompactSet_MapRef_ref(
        self,
        v: *const __Cr_tuple_39ed7<ZoneCompactSet<MapRef>>,
    ) -> usize {
        self.impl__0_tuple_ZoneCompactSet_MapRef_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_ZoneCompactSet_MapRef_ref(
        self,
        v: *const __Cr_tuple_39ed7<ZoneCompactSet<MapRef>>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_ZoneCompactSet_MapRef(*__Cr_get_T_1094_2d401::<ZoneCompactSet<MapRef>>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_CheckForNull_SharedFlag> {
    #[inline]
    pub unsafe fn call_tuple_CheckForNull_SharedFlag_ref(self, v: *const tuple_CheckForNull_SharedFlag) -> usize {
        self.impl__0_1_tuple_CheckForNull_SharedFlag_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_CheckForNull_SharedFlag_ref(
        self,
        v: *const tuple_CheckForNull_SharedFlag,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_CheckForNull_SharedFlag(*get_0_CheckForNull_SharedFlag(v), get_1_CheckForNull_SharedFlag(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ElementsTransition>> {
    #[inline]
    pub unsafe fn call_tuple_ElementsTransition_ref(self, v: *const __Cr_tuple_39ed7<ElementsTransition>) -> usize {
        self.impl__0_tuple_ElementsTransition_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_ElementsTransition_ref(
        self,
        v: *const __Cr_tuple_39ed7<ElementsTransition>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_ElementsTransition(__Cr_get_T_1094_2d401::<ElementsTransition>(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ElementsTransitionWithMultipleSources>> {
    #[inline]
    pub unsafe fn call_tuple_0ef5_ref(
        self,
        v: *const __Cr_tuple_39ed7<ElementsTransitionWithMultipleSources>,
    ) -> usize {
        self.impl__0_tuple_0ef5_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_0ef5_ref(
        self,
        v: *const __Cr_tuple_39ed7<ElementsTransitionWithMultipleSources>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_88ea(__Cr_get_T_1094_2d401::<ElementsTransitionWithMultipleSources>(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<FeedbackSource>> {
    #[inline]
    pub unsafe fn call_tuple_FeedbackSource_ref(self, v: *const __Cr_tuple_39ed7<FeedbackSource>) -> usize {
        self.impl__0_tuple_FeedbackSource_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_FeedbackSource_ref(
        self,
        v: *const __Cr_tuple_39ed7<FeedbackSource>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_FeedbackSource(__Cr_get_T_1094_2d401::<FeedbackSource>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_71b1> {
    #[inline]
    pub unsafe fn call_tuple_71b1_ref(self, v: *const tuple_71b1) -> usize {
        self.impl__0_1_tuple_71b1_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_71b1_ref(
        self,
        v: *const tuple_71b1,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_FeedbackSource_ref_71(get_0_07b0(v), get_1_1a04(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_NameRef_98d9> {
    #[inline]
    pub unsafe fn call_tuple_NameRef_98d9_ref(self, v: *const tuple_NameRef_98d9) -> usize {
        self.impl__0_1_2_3_4_tuple_NameRef_98d9_ref(v, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_tuple_NameRef_98d9_ref(
        self,
        v: *const tuple_NameRef_98d9,
        p2: __Cr_integer_sequence_092f5<usize>,
    ) -> usize {
        fast_hash_combine_NameRef_c876(
            get_0_NameRef_d128(v),
            get_1_NameRef_8a72(v),
            get_2_NameRef_e327(v),
            get_3_NameRef_a056(v),
            get_4_NameRef_211a(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<WasmTypeCheckConfig>> {
    #[inline]
    pub unsafe fn call_tuple_WasmTypeCheckConfig_ref(self, v: *const __Cr_tuple_39ed7<WasmTypeCheckConfig>) -> usize {
        self.impl__0_tuple_WasmTypeCheckConfig_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_WasmTypeCheckConfig_ref(
        self,
        v: *const __Cr_tuple_39ed7<WasmTypeCheckConfig>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_WasmTypeCheckConfig(__Cr_get_T_1094_2d401::<WasmTypeCheckConfig>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_i32> {
    #[inline]
    pub unsafe fn call_tuple_Kind_i32_ref(self, v: *const tuple_Kind_i32) -> usize {
        self.impl__tuple_Kind_i32_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_Kind_i32_ref(
        self,
        v: *const tuple_Kind_i32,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_i32_ref_71(
            __Cr_get_tuple_Kind_i32_ref_1094_7adef(v),
            *__Cr_get_tuple_Kind_i32_ref_1094_ca7c3(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_BinOp_b903> {
    #[inline]
    pub unsafe fn call_tuple_BinOp_b903_ref(self, v: *const tuple_BinOp_b903) -> usize {
        self.impl__0_1_2_3_4_5_tuple_BinOp_b903_ref(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_5_tuple_BinOp_b903_ref(
        self,
        v: *const tuple_BinOp_b903,
        p2: integer_sequence_usize_0_1_2_3_4_5,
    ) -> usize {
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

impl turboshaft_fast_hash_fb89b<tuple_BinOp_5d39> {
    #[inline]
    pub unsafe fn call_tuple_BinOp_5d39_ref(self, v: *const tuple_BinOp_5d39) -> usize {
        self.impl__0_1_2_3_4_tuple_BinOp_5d39_ref(v, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_tuple_BinOp_5d39_ref(
        self,
        v: *const tuple_BinOp_5d39,
        p2: __Cr_integer_sequence_092f5<usize>,
    ) -> usize {
        fast_hash_combine_BinOp_6478(
            *get_0_BinOp_df3b(v),
            *get_1_BinOp_c06d(v),
            *get_2_BinOp_be68(v),
            *get_3_BinOp_2b1d(v),
            *get_4_BinOp_ab34(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_BinOp_ValueType_f902> {
    #[inline]
    pub unsafe fn call_tuple_BinOp_ValueType_f902_ref(self, v: *const tuple_BinOp_ValueType_f902) -> usize {
        self.impl__0_1_2_3_tuple_BinOp_ValueType_f902_ref(v, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_tuple_BinOp_ValueType_f902_ref(
        self,
        v: *const tuple_BinOp_ValueType_f902,
        p2: __Cr_integer_sequence_6d1a1<usize>,
    ) -> usize {
        fast_hash_combine_BinOp_ValueType_982c(
            *get_0_BinOp_9090(v),
            *get_1_BinOp_c2c1(v),
            get_2_BinOp_8cd7(v),
            *get_3_BinOp_f278(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Block_ptr_bool> {
    #[inline]
    pub unsafe fn call_tuple_Block_ptr_bool_ref(self, v: *const tuple_Block_ptr_bool) -> usize {
        self.impl__0_1_tuple_Block_ptr_bool_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_Block_ptr_bool_ref(
        self,
        v: *const tuple_Block_ptr_bool,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_Block_ptr_bool(*get_0_Block_ptr_bool_1094(v), *get_1_Block_ptr_bool_1094(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Block_ptr_3aa7> {
    #[inline]
    pub unsafe fn call_tuple_Block_ptr_3aa7_ref(self, v: *const tuple_Block_ptr_3aa7) -> usize {
        self.impl__0_1_2_tuple_Block_ptr_3aa7_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Block_ptr_3aa7_ref(
        self,
        v: *const tuple_Block_ptr_3aa7,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Block_ptr_96e1(get_0_Block_ptr_2738(v), get_1_Block_ptr_93c3(v), *get_2_Block_ptr_5076(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Block_ptr_Block_ptr_BranchHint> {
    #[inline]
    pub unsafe fn call_tuple_Block_ptr_Block_ptr_BranchHint_ref(
        self,
        v: *const tuple_Block_ptr_Block_ptr_BranchHint,
    ) -> usize {
        self.impl__0_1_2_tuple_Block_ptr_Block_ptr_BranchHint_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Block_ptr_Block_ptr_BranchHint_ref(
        self,
        v: *const tuple_Block_ptr_Block_ptr_BranchHint,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Block_ptr_Block_ptr_BranchHint(
            get_0_Block_ptr_Block_ptr_BranchHint_1094(v),
            *get_1_Block_ptr_Block_ptr_BranchHint_1094(v),
            *get_2_Block_ptr_Block_ptr_BranchHint_1094(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_Assumption_ca6c> {
    #[inline]
    pub unsafe fn call_tuple_Kind_Assumption_ca6c_ref(self, v: *const tuple_Kind_Assumption_ca6c) -> usize {
        self.impl__0_1_2_3_tuple_Kind_Assumption_ca6c_ref(v, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_tuple_Kind_Assumption_ca6c_ref(
        self,
        v: *const tuple_Kind_Assumption_ca6c,
        p2: __Cr_integer_sequence_6d1a1<usize>,
    ) -> usize {
        fast_hash_combine_Kind_Assumption_4877(
            *get_0_Kind_c91d(v),
            *get_1_Kind_cace(v),
            *get_2_Kind_cc4b(v),
            *get_3_Kind_7f01(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_587f> {
    #[inline]
    pub unsafe fn call_tuple_Kind_587f_ref(self, v: *const tuple_Kind_587f) -> usize {
        self.impl__0_1_2_tuple_Kind_587f_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Kind_587f_ref(
        self,
        v: *const tuple_Kind_587f,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_T_CheckForMinusZeroMode_ref_FeedbackSource_ref_(
            get_0_Kind_71c8(v),
            get_1_Kind_8c7b(v),
            get_2_Kind_e693(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_RegisterRepresentation> {
    #[inline]
    pub unsafe fn call_tuple_Kind_RegisterRepresentation_ref(
        self,
        v: *const tuple_Kind_RegisterRepresentation,
    ) -> usize {
        self.impl__0_1_tuple_Kind_RegisterRepresentation_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_Kind_RegisterRepresentation_ref(
        self,
        v: *const tuple_Kind_RegisterRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_RegisterRepresentation_ref_71(
            *get_0_Kind_RegisterRepresentation_1094(v),
            *get_1_Kind_RegisterRepresentation_1094(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_UntaggedKind_InputAssumptions> {
    #[inline]
    pub unsafe fn call_tuple_UntaggedKind_InputAssumptions_ref(
        self,
        v: *const tuple_UntaggedKind_InputAssumptions,
    ) -> usize {
        self.impl__tuple_UntaggedKind_InputAssumptions_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_UntaggedKind_InputAssumptions_ref(
        self,
        v: *const tuple_UntaggedKind_InputAssumptions,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_T_71(
            *__Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1094_b5deb(v),
            *__Cr_get_tuple_UntaggedKind_InputAssumptions_ref_1094_90cd7(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_JSPrimitiveKind_FeedbackSource> {
    #[inline]
    pub unsafe fn call_tuple_JSPrimitiveKind_FeedbackSource_ref(
        self,
        v: *const tuple_JSPrimitiveKind_FeedbackSource,
    ) -> usize {
        self.impl__0_1_tuple_JSPrimitiveKind_FeedbackSource_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_JSPrimitiveKind_FeedbackSource_ref(
        self,
        v: *const tuple_JSPrimitiveKind_FeedbackSource,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_FeedbackSource_ref_71(
            get_0_JSPrimitiveKind_FeedbackSource_1094(v),
            get_1_JSPrimitiveKind_FeedbackSource_1094(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_JSPrimitiveKind_240d> {
    #[inline]
    pub unsafe fn call_tuple_JSPrimitiveKind_240d_ref(self, v: *const tuple_JSPrimitiveKind_240d) -> usize {
        self.impl__0_1_2_3_tuple_JSPrimitiveKind_240d_ref(v, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_tuple_JSPrimitiveKind_240d_ref(
        self,
        v: *const tuple_JSPrimitiveKind_240d,
        p2: __Cr_integer_sequence_6d1a1<usize>,
    ) -> usize {
        fast_hash_combine_JSPrimitiveKind_0076(get_0_c727(v), get_1_8fe3(v), get_2_d7e5(v), get_3_3592(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_Kind_Kind_a4ecc> {
    #[inline]
    pub unsafe fn turboshaft_call_tuple_Kind_Kind_ref_const_cb3f2(self, v: *const __Cr_tuple_Kind_Kind_a4ecc) -> usize {
        self.turboshaft_impl__0_1_tuple_Kind_Kind_ref_integer_sequence_usize_0_1__5bbe4(
            v,
            rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_impl__0_1_tuple_Kind_Kind_ref_integer_sequence_usize_0_1__5bbe4(
        self,
        v: *const __Cr_tuple_Kind_Kind_a4ecc,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_T_71(
            *__Cr_get_tuple_Kind_Kind_ref_1094_82bab::<ConvertOp_Kind>(v),
            *__Cr_get_tuple_Kind_Kind_ref_1094_5c3b7::<ConvertOp_Kind>(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_JSPrimitiveKind_e58c> {
    #[inline]
    pub unsafe fn call_tuple_JSPrimitiveKind_e58c_ref(self, v: *const tuple_JSPrimitiveKind_e58c) -> usize {
        self.impl__0_1_2_3_tuple_JSPrimitiveKind_e58c_ref(v, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_tuple_JSPrimitiveKind_e58c_ref(
        self,
        v: *const tuple_JSPrimitiveKind_e58c,
        p2: __Cr_integer_sequence_6d1a1<usize>,
    ) -> usize {
        fast_hash_combine_JSPrimitiveKind_c0fa(*get_0_6bef(v), *get_1_262f(v), *get_2_4ba6(v), *get_3_bb41(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_FloatRepresentation> {
    #[inline]
    pub unsafe fn call_tuple_Kind_FloatRepresentation_ref(self, v: *const tuple_Kind_FloatRepresentation) -> usize {
        self.impl__tuple_Kind_FloatRepresentation_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_Kind_FloatRepresentation_ref(
        self,
        v: *const tuple_Kind_FloatRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_FloatRepresentation_ref_71(
            *__Cr_get_tuple_Kind_FloatRepresentation_ref_1094_8a647(v),
            *__Cr_get_tuple_Kind_FloatRepresentation_ref_1094_bbfff(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_LazyDeoptOnThrow> {
    #[inline]
    pub unsafe fn call_tuple_Kind_LazyDeoptOnThrow_ref(self, v: *const tuple_Kind_LazyDeoptOnThrow) -> usize {
        self.impl__tuple_Kind_LazyDeoptOnThrow_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_Kind_LazyDeoptOnThrow_ref(
        self,
        v: *const tuple_Kind_LazyDeoptOnThrow,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_Kind_ref_LazyDeoptOnThrow_ref_71(
            *__Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1094_2e8b7(v),
            __Cr_get_tuple_Kind_LazyDeoptOnThrow_ref_1094_c7cdb(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_TrustedPointerTagRange_i32> {
    #[inline]
    pub unsafe fn call_tuple_Kind_TrustedPointerTagRange_i32_ref(
        self,
        v: *const tuple_Kind_TrustedPointerTagRange_i32,
    ) -> usize {
        self.impl__0_1_2_tuple_Kind_TrustedPointerTagRange_i32_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Kind_TrustedPointerTagRange_i32_ref(
        self,
        v: *const tuple_Kind_TrustedPointerTagRange_i32,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Kind_TrustedPointerTagRange_i32(get_0_Kind_e405(v), get_1_Kind_f3e3(v), *get_2_Kind_4d93(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_2c52> {
    #[inline]
    pub unsafe fn call_tuple_Kind_2c52_ref(self, v: *const tuple_Kind_2c52) -> usize {
        self.impl__0_1_2_3_4_5_6_7(v, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5_6_7))
    }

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

impl turboshaft_fast_hash_fb89b<tuple_Kind_d70f> {
    #[inline]
    pub unsafe fn call_tuple_Kind_d70f_ref(self, v: *const tuple_Kind_d70f) -> usize {
        self.impl__0_1_2_3_4(v, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4(self, v: *const tuple_Kind_d70f, p2: __Cr_integer_sequence_092f5<usize>) -> usize {
        fast_hash_combine_Kind_3b93(
            get_0_Kind_361a(v),
            get_1_Kind_8518(v),
            get_2_Kind_4e05(v),
            *get_3_Kind_3fee(v),
            *get_4_Kind_732c(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_Kind_Kind_86261> {
    #[inline]
    pub unsafe fn turboshaft_call_tuple_Kind_Kind_ref_const_2cdad(self, v: *const __Cr_tuple_Kind_Kind_86261) -> usize {
        self.turboshaft_impl__0_1_tuple_Kind_Kind_ref_integer_sequence_usize_0_1__ddbb2(
            v,
            rt::zeroed!(__Cr_integer_sequence_9525d<usize>),
        )
    }

    #[inline(always)]
    pub unsafe fn turboshaft_impl__0_1_tuple_Kind_Kind_ref_integer_sequence_usize_0_1__ddbb2(
        self,
        v: *const __Cr_tuple_Kind_Kind_86261,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_Kind_Kind(
            *__Cr_get_tuple_Kind_Kind_ref_1094_82bab::<LoadOp_Kind>(v),
            *__Cr_get_tuple_Kind_Kind_ref_1094_5c3b7::<LoadOp_Kind>(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_TransformKind_i32> {
    #[inline]
    pub unsafe fn call_tuple_Kind_TransformKind_i32_ref(self, v: *const tuple_Kind_TransformKind_i32) -> usize {
        self.impl__tuple_Kind_TransformKind_i32_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_Kind_TransformKind_i32_ref(
        self,
        v: *const tuple_Kind_TransformKind_i32,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Kind_ref_TransformKind_ref_i32_ref_71(
            __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_d1ff1(v),
            __Cr_get_tuple_Kind_TransformKind_i32_ref_1094_bc3b3(v),
            *__Cr_get_tuple_Kind_TransformKind_i32_ref_1094_f604d(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_AllocationType> {
    #[inline]
    pub unsafe fn call_tuple_Kind_AllocationType_ref(self, v: *const tuple_Kind_AllocationType) -> usize {
        self.impl__0_1_tuple_Kind_AllocationType_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_Kind_AllocationType_ref(
        self,
        v: *const tuple_Kind_AllocationType,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_T_71(*get_0_Kind_AllocationType_1094(v), *get_1_Kind_AllocationType_1094(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_NumericKind_FloatRepresentation> {
    #[inline]
    pub unsafe fn call_tuple_NumericKind_FloatRepresentation_ref(
        self,
        v: *const tuple_NumericKind_FloatRepresentation,
    ) -> usize {
        self.impl__0_1_tuple_NumericKind_FloatRepresentation_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_NumericKind_FloatRepresentation_ref(
        self,
        v: *const tuple_NumericKind_FloatRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_FloatRepresentation_ref_71(*get_0_NumericKind_d096(v), *get_1_NumericKind_3fa5(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_InputAssumptions> {
    #[inline]
    pub unsafe fn call_tuple_Kind_InputAssumptions_ref(self, v: *const tuple_Kind_InputAssumptions) -> usize {
        self.impl__0_1_tuple_Kind_InputAssumptions_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_Kind_InputAssumptions_ref(
        self,
        v: *const tuple_Kind_InputAssumptions,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_T_T_71(*get_0_Kind_InputAssumptions_1094(v), *get_1_Kind_InputAssumptions_1094(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_OpEffects_bool> {
    #[inline]
    pub unsafe fn call_tuple_OpEffects_bool_ref(self, v: *const tuple_OpEffects_bool) -> usize {
        self.impl__0_1_tuple_OpEffects_bool_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_OpEffects_bool_ref(
        self,
        v: *const tuple_OpEffects_bool,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_OpEffects_bool(*get_0_OpEffects_bool(v), *get_1_OpEffects_bool(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_WordRepresentation> {
    #[inline]
    pub unsafe fn call_tuple_Kind_WordRepresentation_ref(self, v: *const tuple_Kind_WordRepresentation) -> usize {
        self.impl__tuple_Kind_WordRepresentation_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_Kind_WordRepresentation_ref(
        self,
        v: *const tuple_Kind_WordRepresentation,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_Kind_ref_WordRepresentation_ref_71(
            *__Cr_get_tuple_Kind_WordRepresentation_ref_1094_da9d5(v),
            *__Cr_get_tuple_Kind_WordRepresentation_ref_1094_18307(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_01ab> {
    #[inline]
    pub unsafe fn call_tuple_01ab_ref(self, v: *const tuple_01ab) -> usize {
        self.impl__0_1_2(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2(self, v: *const tuple_01ab, p2: __Cr_integer_sequence_b668b<usize>) -> usize {
        fast_hash_combine_RegisterRepresentation_ref(*get_0_466e(v), *get_1_b558(v), *get_2_9324(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_dd07> {
    #[inline]
    pub unsafe fn call_tuple_dd07_ref(self, v: *const tuple_dd07) -> usize {
        self.impl__0_1_2_tuple_dd07_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_dd07_ref(
        self,
        v: *const tuple_dd07,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_b665(get_0_b177(v), get_1_08fb(v), get_2_20fd(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_fbcc> {
    #[inline]
    pub unsafe fn call_tuple_fbcc_ref(self, v: *const tuple_fbcc) -> usize {
        self.impl__0_1_2_tuple_fbcc_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_fbcc_ref(
        self,
        v: *const tuple_fbcc,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_ac73(*get_0_6155(v), *get_1_e0cd(v), *get_2_3828(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_RegisterRepresentation_Type_bool> {
    #[inline]
    pub unsafe fn call_tuple_RegisterRepresentation_Type_bool_ref(
        self,
        v: *const tuple_RegisterRepresentation_Type_bool,
    ) -> usize {
        self.impl__0_1_2_tuple_RegisterRepresentation_Type_bool_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_RegisterRepresentation_Type_bool_ref(
        self,
        v: *const tuple_RegisterRepresentation_Type_bool,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_RegisterRepresentation_Type_bool(*get_0_6fcf(v), get_1_8777(v), *get_2_3ebe(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<RegisterRepresentation>> {
    #[inline]
    pub unsafe fn call_tuple_RegisterRepresentation_ref(
        self,
        v: *const __Cr_tuple_39ed7<RegisterRepresentation>,
    ) -> usize {
        self.impl__0_tuple_RegisterRepresentation_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_RegisterRepresentation_ref(
        self,
        v: *const __Cr_tuple_39ed7<RegisterRepresentation>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_RegisterRepresentation(*__Cr_get_T_1094_2d401::<RegisterRepresentation>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_u8> {
    #[inline]
    pub unsafe fn call_tuple_Kind_u8_ref(self, v: *const tuple_Kind_u8) -> usize {
        self.impl__tuple_Kind_u8_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__tuple_Kind_u8_ref(
        self,
        v: *const tuple_Kind_u8,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_Kind_ref_u8_ref_71(
            *__Cr_get_tuple_Kind_u8_ref_1094_cc069(v),
            *__Cr_get_tuple_Kind_u8_ref_1094_ed567(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Mode_Kind_LaneKind_u8_i32> {
    #[inline]
    pub unsafe fn call_tuple_Mode_Kind_LaneKind_u8_i32_ref(self, v: *const tuple_Mode_Kind_LaneKind_u8_i32) -> usize {
        self.impl__0_1_2_3_4_tuple_Mode_Kind_LaneKind_u8_i32_ref(v, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_tuple_Mode_Kind_LaneKind_u8_i32_ref(
        self,
        v: *const tuple_Mode_Kind_LaneKind_u8_i32,
        p2: __Cr_integer_sequence_092f5<usize>,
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

impl turboshaft_fast_hash_fb89b<tuple_Kind_u8_u8> {
    #[inline]
    pub unsafe fn call_tuple_Kind_u8_u8_ref(self, v: *const tuple_Kind_u8_u8) -> usize {
        self.impl__0_1_2_tuple_Kind_u8_u8_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Kind_u8_u8_ref(
        self,
        v: *const tuple_Kind_u8_u8,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Kind_u8_u8(*get_0_Kind_u8_u8_1094(v), *get_1_Kind_u8_u8_1094(v), *get_2_Kind_u8_u8_1094(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_array_u8_16> {
    #[inline]
    pub unsafe fn call_tuple_Kind_array_u8_16_ref(self, v: *const tuple_Kind_array_u8_16) -> usize {
        self.impl__0_1_tuple_Kind_array_u8_16_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_Kind_array_u8_16_ref(
        self,
        v: *const tuple_Kind_array_u8_16,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_Kind_array_u8_16(get_0_Kind_array_u8_16_1094(v), get_1_Kind_array_u8_16_1094(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_b784> {
    #[inline]
    pub unsafe fn call_tuple_Kind_b784_ref(self, v: *const tuple_Kind_b784) -> usize {
        self.impl__0_1_2_tuple_Kind_b784_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Kind_b784_ref(
        self,
        v: *const tuple_Kind_b784,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Kind_5492(get_0_Kind_835b(v), get_1_Kind_9d93(v), *get_2_Kind_7823(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_3350> {
    #[inline]
    pub unsafe fn call_tuple_Kind_3350_ref(self, v: *const tuple_Kind_3350) -> usize {
        self.impl__0_1_2_tuple_Kind_3350_ref(v, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_tuple_Kind_3350_ref(
        self,
        v: *const tuple_Kind_3350,
        p2: __Cr_integer_sequence_b668b<usize>,
    ) -> usize {
        fast_hash_combine_Kind_681c(*get_0_Kind_e9a5(v), *get_1_Kind_cad4(v), *get_2_Kind_c932(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_Kind_5b85> {
    #[inline]
    pub unsafe fn call_tuple_Kind_5b85_ref(self, v: *const tuple_Kind_5b85) -> usize {
        self.impl__0_1_2_3_tuple_Kind_5b85_ref(v, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_tuple_Kind_5b85_ref(
        self,
        v: *const tuple_Kind_5b85,
        p2: __Cr_integer_sequence_6d1a1<usize>,
    ) -> usize {
        fast_hash_combine_Kind_c5ef(get_0_Kind_0fec(v), get_1_Kind_19db(v), get_2_Kind_26ce(v), *get_3_Kind_1bcf(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ModuleTypeIndex>> {
    #[inline]
    pub unsafe fn call_tuple_ModuleTypeIndex_ref(self, v: *const __Cr_tuple_39ed7<ModuleTypeIndex>) -> usize {
        self.impl__0_tuple_ModuleTypeIndex_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_ModuleTypeIndex_ref(
        self,
        v: *const __Cr_tuple_39ed7<ModuleTypeIndex>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_ModuleTypeIndex(*__Cr_get_T_1094_2d401::<ModuleTypeIndex>(v))
    }
}

impl turboshaft_fast_hash_fb89b<tuple_ValueType_e5b7> {
    #[inline]
    pub unsafe fn call_tuple_ValueType_e5b7_ref(self, v: *const tuple_ValueType_e5b7) -> usize {
        self.impl__0_1_2_3_4_tuple_ValueType_e5b7_ref(v, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_2_3_4_tuple_ValueType_e5b7_ref(
        self,
        v: *const tuple_ValueType_e5b7,
        p2: __Cr_integer_sequence_092f5<usize>,
    ) -> usize {
        fast_hash_combine_ValueType_b9c8(
            *get_0_ValueType_e6aa(v),
            get_1_ValueType_2306(v),
            get_2_ValueType_576a(v),
            *get_3_ValueType_351d(v),
            *get_4_ValueType_114d(v),
        )
    }
}

impl turboshaft_fast_hash_fb89b<tuple_ValueType_TrapId> {
    #[inline]
    pub unsafe fn call_tuple_ValueType_TrapId_ref(self, v: *const tuple_ValueType_TrapId) -> usize {
        self.impl__0_1_tuple_ValueType_TrapId_ref(v, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
    }

    #[inline(always)]
    pub unsafe fn impl__0_1_tuple_ValueType_TrapId_ref(
        self,
        v: *const tuple_ValueType_TrapId,
        p2: __Cr_integer_sequence_9525d<usize>,
    ) -> usize {
        fast_hash_combine_ValueType_TrapId(*get_0_ValueType_TrapId(v), *get_1_ValueType_TrapId(v))
    }
}

impl turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ValueType>> {
    #[inline]
    pub unsafe fn call_tuple_ValueType_ref(self, v: *const __Cr_tuple_39ed7<ValueType>) -> usize {
        self.impl__0_tuple_ValueType_ref(v, rt::zeroed!(integer_sequence_usize_0))
    }

    #[inline(always)]
    pub unsafe fn impl__0_tuple_ValueType_ref(
        self,
        v: *const __Cr_tuple_39ed7<ValueType>,
        p2: integer_sequence_usize_0,
    ) -> usize {
        fast_hash_combine_ValueType(*__Cr_get_T_1094_2d401::<ValueType>(v))
    }
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_737c(
    v: bool,
    vs: *const __Cr_optional_15d95<u8>,
    vs_3: *const StrongAlias<SharedFlagTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_023d(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_LazyDeoptOnThrow(
    v: bool,
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_8109b::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_BytecodeOffset(v: *const bool, vs: BytecodeOffset) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_BytecodeOffset(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_TrustedPointerTag(v: bool, vs: TrustedPointerTag) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_48689(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_7433(v: bool, vs: CheckForNull, vs_3: *const __Cr_optional_15d95<u8>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_CheckForNull_6837(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_FeedbackSource(v: *const bool, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_FeedbackSource(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool_TrapId(v: bool, vs: TrapId) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_TrapId(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bool(v: bool) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_bool_ref(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_668eb<T: Copy>(v: *const T) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed::<turboshaft_fast_hash_0e7e9<*const T>>().turboshaft_call_T_const_c0fcb(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_50fc(
    v: *const FastApiCallParameters,
    vs: RegisterRepresentation,
    vs_3: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_0caa(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*const FastApiCallParameters>).turboshaft_call_T_const_c0fcb(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f8e1(v: *const TSCallDescriptor, vs: OpEffects) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_OpEffects(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*const TSCallDescriptor>).turboshaft_call_T_const_c0fcb(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a3ad(
    v: *const ArrayType,
    vs: bool,
    vs_3: *const __Cr_optional_15d95<u8>,
    vs_4: *const StrongAlias<SharedFlagTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool_737c(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*const ArrayType>).turboshaft_call_T_const_c0fcb(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_cb02(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: bool,
    vs_5: CheckForNull,
    vs_6: *const __Cr_optional_15d95<u8>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ModuleTypeIndex_5b9a(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*const StructType>).turboshaft_call_T_const_c0fcb(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bf26(
    v: *const *const StructType,
    vs: *const ModuleTypeIndex,
    vs_3: i32,
    vs_4: CheckForNull,
    vs_5: *const __Cr_optional_15d95<u8>,
    vs_6: WriteBarrierKind,
    vs_7: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ModuleTypeIndex_c568(vs, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*const StructType>).turboshaft_call_T_const_c0fcb(*v),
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
    fast_hash_combine_usize(
        fast_hash_combine_ModuleTypeIndex_086d(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*const StructType>).turboshaft_call_T_const_c0fcb(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7fcf(v: *const StructType, vs: ModuleTypeIndex) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ModuleTypeIndex(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*const StructType>).turboshaft_call_T_const_c0fcb(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_bool_9975(
    v: i32,
    vs: bool,
    vs_3: CheckForNull,
    vs_4: *const __Cr_optional_15d95<u8>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool_7433(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_bool_FeedbackSource(
    v: *const i32,
    vs: *const bool,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool_FeedbackSource(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_bool(v: i32, vs: bool) -> usize {
    fast_hash_combine_usize(fast_hash_combine_bool(vs), rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_i32_bool(v: *const i32, vs: i32, vs_3: bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_bool(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_u8_bool_TrustedPointerTag(
    v: i32,
    vs: u8,
    vs_3: bool,
    vs_4: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_u8_bool_TrustedPointerTag(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_u8(v: i32, vs: u8) -> usize {
    fast_hash_combine_usize(fast_hash_combine_u8(vs), rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_usize(v: i32, vs: usize) -> usize {
    fast_hash_combine_usize(vs, rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_CheckForNull_7ab3(
    v: i32,
    vs: CheckForNull,
    vs_3: *const __Cr_optional_15d95<u8>,
    vs_4: WriteBarrierKind,
    vs_5: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_CheckForNull_30c6(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_CheckForNull_e7c1(v: i32, vs: CheckForNull, vs_3: AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_CheckForNull_AtomicMemoryOrder(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_Block_ptr(v: *const i32, vs: *mut Block) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Block_ptr(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_BlockIndex_BranchHint(v: i32, vs: BlockIndex, vs_3: BranchHint) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_BlockIndex_BranchHint(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_5754(v: *const i32, vs: *const RegisterRepresentation, vs_3: *const i8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_5297(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32_ModuleTypeIndex_u8_bool(
    v: i32,
    vs: ModuleTypeIndex,
    vs_3: u8,
    vs_4: bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ModuleTypeIndex_u8_bool(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_i32(v: i32) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).call_i32_ref(v))
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_7c6d7<const N: usize>(v: *const __Cr_array_b7f31<u8, N>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed::<turboshaft_fast_hash_a0b11<__Cr_array_b7f31<u8, N>>>().call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d216(
    v: *const __Cr_optional_15d95<u8>,
    vs: i32,
    vs_3: u8,
    vs_4: bool,
    vs_5: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_u8_bool_TrustedPointerTag(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_023d(
    v: *const __Cr_optional_15d95<u8>,
    vs: *const StrongAlias<SharedFlagTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_8109b::<SharedFlagTag>(vs),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_967e(
    v: *const __Cr_optional_15d95<u8>,
    vs: WriteBarrierKind,
    vs_3: ArraySetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_WriteBarrierKind_Kind(vs, vs_3),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_1f55(
    v: *const __Cr_optional_15d95<u8>,
    vs: WriteBarrierKind,
    vs_3: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_T_T_71(vs, vs_3),
        rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_optional_AtomicMemoryOrder(v: *const __Cr_optional_15d95<u8>) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(fast_hash_optional_AtomicMemoryOrder).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple(v: __Cr_tuple_ae173) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_ae173>).call_tuple_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_bool_TrapId(v: *const tuple_bool_TrapId) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_bool_TrapId>).call_tuple_bool_TrapId_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_bool(v: *const __Cr_tuple_39ed7<bool>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<bool>>).call_tuple_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_0b825<T: Copy>(v: *const __Cr_tuple_39ed7<*const T>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed::<turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<*const T>>>().turboshaft_call_T_const_e8377(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0d75(v: *const tuple_919a) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_919a>).call_tuple_919a_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_18f6(v: *const tuple_0317) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_0317>).call_tuple_0317_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_17b5(v: *const tuple_c060) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_c060>).call_tuple_c060_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b29f(v: *const tuple_3f4e) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_3f4e>).call_tuple_3f4e_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2a53(v: *const tuple_a1a0) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_a1a0>).call_tuple_a1a0_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ec0d(v: *const tuple_d707) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_d707>).call_tuple_d707_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_i32_i32_bool(v: *const tuple_i32_i32_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_i32_i32_bool>).call_tuple_i32_i32_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aadd(v: *const tuple_i32_5ef2) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_i32_5ef2>).call_tuple_i32_5ef2_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_i32(v: *const __Cr_tuple_39ed7<i32>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<i32>>).call_tuple_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_34bdf<const N: usize>(
    v: *const __Cr_tuple_39ed7<__Cr_array_b7f31<u8, N>>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed::<turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<__Cr_array_b7f31<u8, N>>>>()
            .turboshaft_call_T_const_c9d3d(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_u8(v: *const __Cr_tuple_39ed7<u8>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u8>>).call_tuple_u8_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_u32(v: *const __Cr_tuple_39ed7<u32>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u32>>).call_tuple_u32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c7be(v: *const tuple_usize_NameRef_d430) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_usize_NameRef_d430>).call_tuple_usize_NameRef_d430_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_usize(v: *const __Cr_tuple_39ed7<usize>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<usize>>).call_tuple_usize_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_u16_RegisterRepresentation(v: *const tuple_u16_RegisterRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_u16_RegisterRepresentation>)
            .call_tuple_u16_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_SharedFlag_bool(v: *const tuple_SharedFlag_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_SharedFlag_bool>).call_tuple_SharedFlag_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_LazyDeoptOnThrow(v: *const tuple_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_LazyDeoptOnThrow>).call_tuple_LazyDeoptOnThrow_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6c1c(v: *const tuple_Vector_Case_Block_ptr_BranchHint) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Vector_Case_Block_ptr_BranchHint>)
            .call_tuple_Vector_Case_Block_ptr_BranchHint_ref(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_d6241(v: *const __Cr_tuple_39ed7<u8>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u8>>).turboshaft_call_T_const_32345(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5ba0(v: *const tuple_AllocationType_c697) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_AllocationType_c697>).call_tuple_AllocationType_c697_ref(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_2d631(v: *const __Cr_tuple_39ed7<u32>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u32>>).turboshaft_call_T_const_c0faf(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_CreateArgumentsType_i32(v: *const tuple_CreateArgumentsType_i32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_CreateArgumentsType_i32>)
            .call_tuple_CreateArgumentsType_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Handle_FeedbackCell(v: *const __Cr_tuple_39ed7<Handle<FeedbackCell>>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(fast_hash_tuple_Handle_FeedbackCell).call_tuple_Handle_FeedbackCell_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ff8d(v: *const tuple_Conversion_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Conversion_LazyDeoptOnThrow>)
            .call_tuple_Conversion_LazyDeoptOnThrow_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_RootIndex(v: *const __Cr_tuple_39ed7<u16>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<u16>>).call_tuple_RootIndex_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ExternalPointerTagRange(v: *const __Cr_tuple_39ed7<TagRange>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<TagRange>>).call_tuple_ExternalPointerTagRange_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f82e(v: *const tuple_28dc) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_28dc>).call_tuple_28dc_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ZoneCompactSet_MapRef(
    v: *const __Cr_tuple_39ed7<ZoneCompactSet<MapRef>>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(fast_hash_tuple_ZoneCompactSet_MapRef).call_tuple_ZoneCompactSet_MapRef_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_CheckForNull_SharedFlag(v: *const tuple_CheckForNull_SharedFlag) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_CheckForNull_SharedFlag>)
            .call_tuple_CheckForNull_SharedFlag_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ElementsTransition(v: *const __Cr_tuple_39ed7<ElementsTransition>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ElementsTransition>>)
            .call_tuple_ElementsTransition_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_80bf(v: *const __Cr_tuple_39ed7<ElementsTransitionWithMultipleSources>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ElementsTransitionWithMultipleSources>>)
            .call_tuple_0ef5_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_FeedbackSource(v: *const __Cr_tuple_39ed7<FeedbackSource>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<FeedbackSource>>).call_tuple_FeedbackSource_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8d40(v: *const tuple_71b1) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_71b1>).call_tuple_71b1_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_adb7(v: *const tuple_NameRef_98d9) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_NameRef_98d9>).call_tuple_NameRef_98d9_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_TrapId(v: *const __Cr_tuple_39ed7<i32>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<i32>>).call_tuple_TrapId_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_WasmTypeCheckConfig(v: *const __Cr_tuple_39ed7<WasmTypeCheckConfig>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<WasmTypeCheckConfig>>)
            .call_tuple_WasmTypeCheckConfig_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_i32_ref(v: *const tuple_Kind_i32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_i32>).call_tuple_Kind_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0ca3(v: *const tuple_BinOp_b903) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_BinOp_b903>).call_tuple_BinOp_b903_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_80b6(v: *const tuple_BinOp_5d39) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_BinOp_5d39>).call_tuple_BinOp_5d39_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_007b(v: *const tuple_BinOp_ValueType_f902) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_BinOp_ValueType_f902>).call_tuple_BinOp_ValueType_f902_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Block_ptr_bool(v: *const tuple_Block_ptr_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Block_ptr_bool>).call_tuple_Block_ptr_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b9a5(v: *const tuple_Block_ptr_3aa7) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Block_ptr_3aa7>).call_tuple_Block_ptr_3aa7_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_45c3(v: *const tuple_Block_ptr_Block_ptr_BranchHint) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Block_ptr_Block_ptr_BranchHint>)
            .call_tuple_Block_ptr_Block_ptr_BranchHint_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_49d8(v: *const tuple_Kind_Assumption_ca6c) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_Assumption_ca6c>).call_tuple_Kind_Assumption_ca6c_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_20f6(v: *const tuple_Kind_587f) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_587f>).call_tuple_Kind_587f_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5cf0(v: *const tuple_Kind_RegisterRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_RegisterRepresentation>)
            .call_tuple_Kind_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_UntaggedKind_InputAssumptions_ref(
    v: *const tuple_UntaggedKind_InputAssumptions,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_UntaggedKind_InputAssumptions>)
            .call_tuple_UntaggedKind_InputAssumptions_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6943(v: *const tuple_JSPrimitiveKind_FeedbackSource) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_JSPrimitiveKind_FeedbackSource>)
            .call_tuple_JSPrimitiveKind_FeedbackSource_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_e685(v: *const tuple_JSPrimitiveKind_240d) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_JSPrimitiveKind_240d>).call_tuple_JSPrimitiveKind_240d_ref(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_17255(
    v: *const __Cr_tuple_Kind_Kind_a4ecc,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_Kind_Kind_a4ecc>)
            .turboshaft_call_tuple_Kind_Kind_ref_const_cb3f2(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_263f(v: *const tuple_JSPrimitiveKind_e58c) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_JSPrimitiveKind_e58c>).call_tuple_JSPrimitiveKind_e58c_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_FloatRepresentation_ref(v: *const tuple_Kind_FloatRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_FloatRepresentation>)
            .call_tuple_Kind_FloatRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_ref(v: *const tuple_Kind_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_LazyDeoptOnThrow>).call_tuple_Kind_LazyDeoptOnThrow_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0879(v: *const tuple_Kind_TrustedPointerTagRange_i32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_TrustedPointerTagRange_i32>)
            .call_tuple_Kind_TrustedPointerTagRange_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9c88(v: *const tuple_Kind_2c52) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_2c52>).call_tuple_Kind_2c52_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d96c(v: *const tuple_Kind_d70f) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_d70f>).call_tuple_Kind_d70f_ref(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_a578e(
    v: *const __Cr_tuple_Kind_Kind_86261,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_Kind_Kind_86261>)
            .turboshaft_call_tuple_Kind_Kind_ref_const_2cdad(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_TransformKind_i32_ref(v: *const tuple_Kind_TransformKind_i32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_TransformKind_i32>).call_tuple_Kind_TransformKind_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_AllocationType(v: *const tuple_Kind_AllocationType) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_AllocationType>).call_tuple_Kind_AllocationType_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_00e6(v: *const tuple_NumericKind_FloatRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_NumericKind_FloatRepresentation>)
            .call_tuple_NumericKind_FloatRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_InputAssumptions(v: *const tuple_Kind_InputAssumptions) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_InputAssumptions>).call_tuple_Kind_InputAssumptions_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_OpEffects_bool(v: *const tuple_OpEffects_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_OpEffects_bool>).call_tuple_OpEffects_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_WordRepresentation_ref(v: *const tuple_Kind_WordRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_WordRepresentation>)
            .call_tuple_Kind_WordRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c71e(v: *const tuple_01ab) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_01ab>).call_tuple_01ab_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6d4b(v: *const tuple_dd07) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_dd07>).call_tuple_dd07_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_77ae(v: *const tuple_fbcc) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_fbcc>).call_tuple_fbcc_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_dcfe(v: *const tuple_RegisterRepresentation_Type_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_RegisterRepresentation_Type_bool>)
            .call_tuple_RegisterRepresentation_Type_bool_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_RegisterRepresentation(
    v: *const __Cr_tuple_39ed7<RegisterRepresentation>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<RegisterRepresentation>>)
            .call_tuple_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_u8_ref(v: *const tuple_Kind_u8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_u8>).call_tuple_Kind_u8_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Mode_Kind_LaneKind_u8_i32(v: *const tuple_Mode_Kind_LaneKind_u8_i32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Mode_Kind_LaneKind_u8_i32>)
            .call_tuple_Mode_Kind_LaneKind_u8_i32_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_u8_u8(v: *const tuple_Kind_u8_u8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_u8_u8>).call_tuple_Kind_u8_u8_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_Kind_array_u8_16(v: *const tuple_Kind_array_u8_16) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_array_u8_16>).call_tuple_Kind_array_u8_16_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_313f(v: *const tuple_Kind_b784) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_b784>).call_tuple_Kind_b784_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b0a5(v: *const tuple_Kind_3350) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_3350>).call_tuple_Kind_3350_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_e237(v: *const tuple_Kind_5b85) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_Kind_5b85>).call_tuple_Kind_5b85_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ModuleTypeIndex(v: *const __Cr_tuple_39ed7<ModuleTypeIndex>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ModuleTypeIndex>>).call_tuple_ModuleTypeIndex_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_68a6(v: *const tuple_ValueType_e5b7) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_ValueType_e5b7>).call_tuple_ValueType_e5b7_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ValueType_TrapId(v: *const tuple_ValueType_TrapId) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<tuple_ValueType_TrapId>).call_tuple_ValueType_TrapId_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_tuple_ValueType(v: *const __Cr_tuple_39ed7<ValueType>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_fb89b<__Cr_tuple_39ed7<ValueType>>).call_tuple_ValueType_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_bool_TrustedPointerTag(v: u8, vs: bool, vs_3: TrustedPointerTag) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool_TrustedPointerTag(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).call_u8_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_bool(v: u8, vs: bool) -> usize {
    fast_hash_combine_usize(fast_hash_combine_bool(vs), rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).call_u8_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_i32(v: *const u8, vs: i32) -> usize {
    fast_hash_combine_usize(fast_hash_combine_i32(vs), rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).call_u8_ref(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8_u8(v: u8, vs: u8) -> usize {
    fast_hash_combine_usize(fast_hash_combine_u8(vs), rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).call_u8_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u8(v: u8) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).call_u8_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u32(v: u32) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(turboshaft_fast_hash_0e7e9<u32>).call_u32_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_i32_BlockIndex_BranchHint(
    v: *const usize,
    vs: i32,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_BlockIndex_BranchHint(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_u8(v: usize, vs: u8) -> usize {
    fast_hash_combine_usize(fast_hash_combine_u8(vs), rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_819d(
    v: *const usize,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: *const usize,
    vs_6: usize,
    vs_7: Flags<u32, u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_usize_usize_120c(vs, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_120c(
    v: *const usize,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: *const usize,
    vs_5: usize,
    vs_6: Flags<u32, u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_usize_usize_54c0(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_54c0(
    v: *const usize,
    vs: *const usize,
    vs_3: *const usize,
    vs_4: usize,
    vs_5: Flags<u32, u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_usize_usize_usize_Flags_Flag_u32(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_usize_Flags_Flag_u32(
    v: *const usize,
    vs: *const usize,
    vs_3: usize,
    vs_4: Flags<u32, u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_usize_usize_Flags_Flag_u32(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_usize_Flags_Flag_u32(v: *const usize, vs: usize, vs_3: Flags<u32, u32>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_usize_Flags_Flag_u32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_Flags_Flag_u32(v: usize, vs: Flags<u32, u32>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Flags_Flag_u32(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_NameRef_b85b(
    v: *const usize,
    vs: *const NameRef,
    vs_3: *const FeedbackSource,
    vs_4: bool,
    vs_5: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_NameRef_fc04(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_EffectHandler(v: usize, vs: *const EffectHandler) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_EffectHandler(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_OpIndex(v: usize, vs: OpIndex) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_OpIndex(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_usize_Case(v: *const usize, vs: SwitchOp_Case) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Case(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_u16_RegisterRepresentation(v: u16, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_RegisterRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u16>).call_u16_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Flags_Flag_u32(v: Flags<u32, u32>) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Flags_Flag_u32).call_Flags_Flag_u32_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckMapsFlags_FeedbackSource(
    v: *const Flags<u8, u8>,
    vs: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_FeedbackSource(vs),
        rt::zeroed!(fast_hash_CheckMapsFlags).call_CheckMapsFlags_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_SharedFlag_bool(v: *const StrongAlias<SharedFlagTag, bool>, vs: bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool(vs),
        rt::zeroed!(fast_hash_SharedFlag).turboshaft_call_T_const_a120b(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_SharedFlag_0379(
    v: *const StrongAlias<SharedFlagTag, bool>,
    vs: *const __Cr_optional_15d95<u8>,
    vs_3: WriteBarrierKind,
    vs_4: ArraySetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_967e(vs, vs_3, vs_4),
        rt::zeroed!(fast_hash_SharedFlag).turboshaft_call_T_const_a120b(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_SharedFlag_AtomicMemoryOrder(
    v: *const StrongAlias<SharedFlagTag, bool>,
    vs: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_efc47(vs),
        rt::zeroed!(fast_hash_SharedFlag).turboshaft_call_T_const_a120b(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_8109b<T: Copy>(v: *const StrongAlias<T, bool>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed::<turboshaft_fast_hash_0e7e9<StrongAlias<T, bool>>>().turboshaft_call_T_const_a120b(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_241f(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const bool,
    vs_3: BytecodeOffset,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool_BytecodeOffset(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple(
    v: base_Vector_d161b<OpIndex>,
    vs: __Cr_tuple_ae173,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a7ce(v: base_Vector_d161b<OpIndex>, vs: *const tuple_bool_TrapId) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_bool_TrapId(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_bool(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_bool(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_6f89f<T: Copy>(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<*const T>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_0b825::<T>(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_04ff(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_919a) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_0d75(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2b5c(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_0317) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_18f6(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_45bc(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_c060) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_17b5(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ed32(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_3f4e) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b29f(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ac52(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_a1a0) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_2a53(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_dfe1(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_d707) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ec0d(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9702(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_i32_i32_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_i32_i32_bool(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_35b9(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_i32_5ef2) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_aadd(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_i32(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<i32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_i32(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_28849<const N: usize>(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<__Cr_array_b7f31<u8, N>>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_34bdf::<N>(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_u8(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<u8>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_u8(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_u32(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_u32(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_4253(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_usize_NameRef_d430,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_c7be(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_tuple_usize(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<usize>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_usize(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ff6b(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_u16_RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_u16_RegisterRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b44f(v: base_Vector_d161b<OpIndex>, vs: *const tuple_SharedFlag_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_SharedFlag_bool(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c113(v: base_Vector_d161b<OpIndex>, vs: *const tuple_LazyDeoptOnThrow) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_LazyDeoptOnThrow(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7da3(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_Vector_Case_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_6c1c(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_8e8dd(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<u8>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_d6241(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_32dc(v: base_Vector_d161b<OpIndex>, vs: *const tuple_AllocationType_c697) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_5ba0(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_56577(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<u32>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_2d631(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_29d0(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_CreateArgumentsType_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_CreateArgumentsType_i32(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8d80(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<Handle<FeedbackCell>>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Handle_FeedbackCell(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a903(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_Conversion_LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ff8d(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8154(v: base_Vector_d161b<OpIndex>, vs: *const __Cr_tuple_39ed7<u16>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_RootIndex(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aee1(v: base_Vector_d161b<OpIndex>, vs: *const __Cr_tuple_39ed7<TagRange>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_ExternalPointerTagRange(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b9c8(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_28dc) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_f82e(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2f3c(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<ZoneCompactSet<MapRef>>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_ZoneCompactSet_MapRef(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f5df(v: base_Vector_d161b<OpIndex>, vs: *const tuple_CheckForNull_SharedFlag) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_CheckForNull_SharedFlag(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b0c9(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<ElementsTransition>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_ElementsTransition(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a838(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<ElementsTransitionWithMultipleSources>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_80bf(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f84f(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<FeedbackSource>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_FeedbackSource(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_275c(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_71b1) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_8d40(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ff17(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_NameRef_98d9) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_adb7(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_56f0(v: base_Vector_d161b<OpIndex>, vs: *const __Cr_tuple_39ed7<i32>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_TrapId(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c6bd(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<WasmTypeCheckConfig>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_WasmTypeCheckConfig(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_i32_ref_71(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_i32_ref(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7d4a(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_BinOp_b903) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_0ca3(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b360(v: base_Vector_d161b<OpIndex>, vs: *const tuple_BinOp_5d39) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_80b6(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_41be(v: base_Vector_d161b<OpIndex>, vs: *const tuple_BinOp_ValueType_f902) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_007b(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6865(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Block_ptr_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Block_ptr_bool(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f197(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Block_ptr_3aa7) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b9a5(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0823(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_Block_ptr_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_45c3(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_338a(v: base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_Assumption_ca6c) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_49d8(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_36be(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_587f) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_20f6(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_27cb(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_5cf0(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_ref_tuple_UntaggedKind_Inp(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_UntaggedKind_InputAssumptions,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_UntaggedKind_InputAssumptions_ref(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_70c8(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_JSPrimitiveKind_FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_6943(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_edb8(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_JSPrimitiveKind_240d,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_e685(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a926(v: base_Vector_d161b<OpIndex>, vs: *const __Cr_tuple_Kind_Kind_a4ecc) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_17255(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6951(v: base_Vector_d161b<OpIndex>, vs: *const tuple_JSPrimitiveKind_e58c) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_263f(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_FloatRepres(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_FloatRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_FloatRepresentation_ref(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_LazyDeoptOn(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_LazyDeoptOnThrow_ref(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9ba9(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_TrustedPointerTagRange_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_0879(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ae90(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_2c52) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_9c88(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9cb5(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_d70f) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_d96c(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_08a1(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_Kind_Kind_86261,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_tuple_Kind_Kind_tuple_Kind_Kind_ref_71_a578e(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_TransformKi(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_TransformKind_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_TransformKind_i32_ref(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d37d(v: base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_AllocationType) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_AllocationType(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_913f(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_NumericKind_FloatRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_00e6(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_dcae(v: base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_InputAssumptions) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_InputAssumptions(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_6410(v: base_Vector_d161b<OpIndex>, vs: *const tuple_OpEffects_bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_OpEffects_bool(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_WordReprese(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_WordRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_WordRepresentation_ref(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c6bf(v: base_Vector_d161b<OpIndex>, vs: *const tuple_01ab) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_c71e(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bbd7(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_dd07) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_6d4b(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_37c3(v: base_Vector_d161b<OpIndex>, vs: *const tuple_fbcc) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_77ae(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_3857(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_RegisterRepresentation_Type_bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_dcfe(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_1d98(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<RegisterRepresentation>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_RegisterRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_u8_ref_71(
    v: base_Vector_d161b<OpIndex>,
    vs: *const tuple_Kind_u8,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_u8_ref(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_428a(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const tuple_Mode_Kind_LaneKind_u8_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Mode_Kind_LaneKind_u8_i32(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_3b92(v: base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_u8_u8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_u8_u8(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_a4cf(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_array_u8_16) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_Kind_array_u8_16(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7956(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_b784) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_313f(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_bfdc(v: base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_3350) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b0a5(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b6ff(v: *const base_Vector_d161b<OpIndex>, vs: *const tuple_Kind_5b85) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_e237(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f646(
    v: base_Vector_d161b<OpIndex>,
    vs: *const __Cr_tuple_39ed7<ModuleTypeIndex>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_ModuleTypeIndex(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_c9a1(v: base_Vector_d161b<OpIndex>, vs: *const tuple_ValueType_e5b7) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_68a6(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_fced(v: base_Vector_d161b<OpIndex>, vs: *const tuple_ValueType_TrapId) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_ValueType_TrapId(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_d78f(v: base_Vector_d161b<OpIndex>, vs: *const __Cr_tuple_39ed7<ValueType>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_tuple_ValueType(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_u32(v: *const base_Vector_d161b<OpIndex>, vs: u32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_u32(vs),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex_usize(v: base_Vector_d161b<OpIndex>, vs: usize) -> usize {
    fast_hash_combine_usize(
        vs,
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7183(v: base_Vector_d161b<OpIndex>, vs: BlockIndex, vs_3: bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_BlockIndex_bool(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0ce3(v: base_Vector_d161b<OpIndex>, vs: BlockIndex, vs_3: BranchHint) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_BlockIndex_BranchHint(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_8778(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const BlockIndex,
    vs_3: *const BlockIndex,
    vs_4: base_Vector_02473<EffectHandler>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_BlockIndex_9ce8(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aa54(
    v: base_Vector_d161b<OpIndex>,
    vs: BlockIndex,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_BlockIndex_BlockIndex_BranchHint(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_af7c(
    v: *const base_Vector_d161b<OpIndex>,
    vs: *const TSCallDescriptor,
    vs_3: OpEffects,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_TSCallDescriptor_OpEffects(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_const_OpIndex(v: base_Vector_d161b<OpIndex>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>>).call_Vector_const_OpIndex(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_EffectHandler(v: base_Vector_02473<EffectHandler>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_02473<EffectHandler>>).call_Vector_EffectHandler(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Vector_Case_Block_ptr_BranchHint(
    v: *const base_Vector_02473<SwitchOp_Case>,
    vs: *mut Block,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Block_ptr_BranchHint(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_03d61<base_Vector_02473<SwitchOp_Case>>).call(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_efc47(v: u8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_T_T_71(v: u8, vs: u8) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_efc47(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BytecodeOffset(v: BytecodeOffset) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<BytecodeOffset>).call_BytecodeOffset_ref(v),
    )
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
    vs_8: Flags<u32, u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_usize_usize_819d(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_CodeEntrypointTag_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_8402d(v: u32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u32>).turboshaft_call_T_const_b6171(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_T_i32_ref_71(v: *const u8, vs: i32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Handle_FeedbackCell(v: Handle<FeedbackCell>) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(fast_hash_Handle_FeedbackCell).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_MaybeHandle_Map_MaybeHandle_Map(
    v: *const MaybeHandle<Map>,
    vs: MaybeHandle<Map>,
) -> usize {
    fast_hash_combine_usize(fast_hash_combine_MaybeHandle_Map(vs), rt::zeroed!(fast_hash_MaybeHandle_Map).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_MaybeHandle_Map(v: MaybeHandle<Map>) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(fast_hash_MaybeHandle_Map).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Conversion_LazyDeoptOnThrow(
    v: Object_Conversion,
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_8109b::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).turboshaft_call_T_const_e6855(v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_T_71_48689(v: u16) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u16>).turboshaft_call_T_const_498d9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ExternalPointerTagRange(v: TagRange) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<TagRange>).turboshaft_call_T_const_cfe97(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_TrustedPointerTagRange_i32(v: *const TagRange, vs: i32) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<TagRange>).turboshaft_call_T_const_cfe97(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_38ec(
    v: *const ZoneCompactSet<MapRef>,
    vs: *const Flags<u8, u8>,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_CheckMapsFlags_FeedbackSource(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ZoneCompactSet<MapRef>>).call_ZoneCompactSet_MapRef_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ZoneCompactSet_MapRef(v: ZoneCompactSet<MapRef>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ZoneCompactSet<MapRef>>).call_ZoneCompactSet_MapRef_ref(v),
    )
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
    vs_9: Flags<u32, u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_5c6b(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8, vs_9),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u32>).turboshaft_call_T_const_b6171(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_T_FeedbackSource_ref_71(v: *const u8, vs: *const FeedbackSource) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_FeedbackSource(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_30c6(
    v: CheckForNull,
    vs: *const __Cr_optional_15d95<u8>,
    vs_3: WriteBarrierKind,
    vs_4: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_1f55(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_CheckForNull_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_6837(v: CheckForNull, vs: *const __Cr_optional_15d95<u8>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_optional_AtomicMemoryOrder(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_CheckForNull_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_SharedFlag(
    v: CheckForNull,
    vs: *const StrongAlias<SharedFlagTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_8109b::<SharedFlagTag>(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_CheckForNull_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_CheckForNull_AtomicMemoryOrder(v: CheckForNull, vs: AtomicMemoryOrder) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_efc47(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_CheckForNull_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ElementsTransition(v: *const ElementsTransition) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ElementsTransition>).call_ElementsTransition_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_88ea(v: *const ElementsTransitionWithMultipleSources) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ElementsTransitionWithMultipleSources>)
            .call_ElementsTransitionWithMultipleSources_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FeedbackSource_d386(
    v: *const FeedbackSource,
    vs: bool,
    vs_3: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool_LazyDeoptOnThrow(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<FeedbackSource>).call_FeedbackSource_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FeedbackSource_b604(v: *const FeedbackSource, vs: CheckForMinusZeroMode) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_efc47(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<FeedbackSource>).call_FeedbackSource_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FeedbackSource(v: *const FeedbackSource) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<FeedbackSource>).call_FeedbackSource_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_T_RegisterRepresentation_ref_71(v: u8, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_RegisterRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_NameRef_fc04(
    v: *const NameRef,
    vs: *const FeedbackSource,
    vs_3: bool,
    vs_4: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_FeedbackSource_d386(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<NameRef>).turboshaft_call_T_const_dffb1(v),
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
    fast_hash_combine_usize(
        fast_hash_combine_0e88(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<NameRef>).turboshaft_call_T_const_dffb1(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_TrapId(v: TrapId) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<i32>).turboshaft_call_T_const_e6855(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_WasmTypeCheckConfig(v: *const WasmTypeCheckConfig) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<WasmTypeCheckConfig>).call_WasmTypeCheckConfig_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0e88(
    v: *const WeakHomomorphicFixedArrayRef,
    vs: *const i32,
    vs_3: *const bool,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_bool_FeedbackSource(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<WeakHomomorphicFixedArrayRef>).turboshaft_call_T_const_dffb1(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_WriteBarrierKind_7e26(
    v: *const WriteBarrierKind,
    vs: *const __Cr_optional_15d95<u8>,
    vs_3: i32,
    vs_4: u8,
    vs_5: bool,
    vs_6: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_d216(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_WriteBarrierKind_Kind(v: WriteBarrierKind, vs: ArraySetOp_Kind) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Kind(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind(v: ArraySetOp_Kind) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).turboshaft_call_Kind_ref_const_ab0b1(v),
    )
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
    fast_hash_combine_usize(
        fast_hash_combine_e272(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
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
    fast_hash_combine_usize(
        fast_hash_combine_aefc(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BinOp_ValueType_982c(
    v: AtomicRMWOp_BinOp,
    vs: ValueType,
    vs_3: *const StrongAlias<SharedFlagTag, bool>,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ValueType_f751(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_bool(v: *mut Block, vs: bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*mut Block>).call_Block_ptr_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_Vector_EffectHandler(
    v: *const *mut Block,
    vs: base_Vector_02473<EffectHandler>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_EffectHandler(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*mut Block>).call_Block_ptr_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_BranchHint(v: *mut Block, vs: BranchHint) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_efc47(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*mut Block>).call_Block_ptr_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_96e1(
    v: *const *mut Block,
    vs: *const *mut Block,
    vs_3: base_Vector_02473<EffectHandler>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Block_ptr_Vector_EffectHandler(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*mut Block>).call_Block_ptr_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr_Block_ptr_BranchHint(
    v: *const *mut Block,
    vs: *mut Block,
    vs_3: BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Block_ptr_BranchHint(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*mut Block>).call_Block_ptr_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Block_ptr(v: *mut Block) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<*mut Block>).call_Block_ptr_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_bool(v: BlockIndex, vs: bool) -> usize {
    fast_hash_combine_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_BlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_usize(v: BlockIndex, vs: usize) -> usize {
    fast_hash_combine_usize(vs, rt::zeroed!(fast_hash_BlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_Vector_EffectHandler(
    v: *const BlockIndex,
    vs: base_Vector_02473<EffectHandler>,
) -> usize {
    fast_hash_combine_usize(fast_hash_combine_Vector_EffectHandler(vs), rt::zeroed!(fast_hash_BlockIndex).call(*v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_BranchHint(v: BlockIndex, vs: BranchHint) -> usize {
    fast_hash_combine_usize(turboshaft_fast_hash_combine_T_71_efc47(vs), rt::zeroed!(fast_hash_BlockIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_BlockIndex_9ce8(
    v: *const BlockIndex,
    vs: *const BlockIndex,
    vs_3: base_Vector_02473<EffectHandler>,
) -> usize {
    fast_hash_combine_usize(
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
    fast_hash_combine_usize(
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
    fast_hash_combine_usize(
        fast_hash_combine_7192(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_Assumption_4877(
    v: ChangeOp_Kind,
    vs: ChangeOp_Assumption,
    vs_3: RegisterRepresentation,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Assumption_f02d(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_T_CheckForMinusZeroMode_ref_FeedbackSource_ref_(
    v: *const u8,
    vs: *const CheckForMinusZeroMode,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_T_FeedbackSource_ref_71(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_JSPrimitiveKind_0076(
    v: *const ConvertJSPrimitiveToUntaggedOrDeoptOp_JSPrimitiveKind,
    vs: *const ConvertJSPrimitiveToUntaggedOrDeoptOp_UntaggedKind,
    vs_3: *const CheckForMinusZeroMode,
    vs_4: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_T_CheckForMinusZeroMode_ref_FeedbackSource_ref_(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_JSPrimitiveKind_c0fa(
    v: ConvertUntaggedToJSPrimitiveOp_JSPrimitiveKind,
    vs: RegisterRepresentation,
    vs_3: ConvertUntaggedToJSPrimitiveOp_InputInterpretation,
    vs_4: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_RegisterRepresentation_ref(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_EffectHandler(v: *const EffectHandler) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        fast_hash_EffectHandler::call(&mut rt::zeroed!(fast_hash_EffectHandler), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_T_FloatRepresentation_ref_71(v: u8, vs: FloatRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_FloatRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_9faa(v: FloatRepresentation, vs: WordRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<FloatRepresentation>).call_FloatRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_FloatRepresentation(v: FloatRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<FloatRepresentation>).call_FloatRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_ref_LazyDeoptOnThrow_ref_71(
    v: u8,
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_8109b::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_TrustedPointerTagRange_i32(
    v: *const LoadOp_Kind,
    vs: *const TagRange,
    vs_3: i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_TrustedPointerTagRange_i32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<LoadOp_Kind>).turboshaft_call_Kind_ref_const_0bab7(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_5d75(
    v: *const LoadOp_Kind,
    vs: *const MemoryRepresentation,
    vs_3: *const WriteBarrierKind,
    vs_4: *const __Cr_optional_15d95<u8>,
    vs_5: i32,
    vs_6: u8,
    vs_7: bool,
    vs_8: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_f0d5(vs, vs_3, vs_4, vs_5, vs_6, vs_7, vs_8),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<LoadOp_Kind>).turboshaft_call_Kind_ref_const_0bab7(*v),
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
    fast_hash_combine_usize(
        fast_hash_combine_beb9(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<LoadOp_Kind>).turboshaft_call_Kind_ref_const_0bab7(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_LaneKind_u8_i32(
    v: *const LoadOp_Kind,
    vs: *const Simd128LaneMemoryOp_LaneKind,
    vs_3: *const u8,
    vs_4: i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_LaneKind_u8_i32(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<LoadOp_Kind>).turboshaft_call_Kind_ref_const_0bab7(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_Kind(v: LoadOp_Kind, vs: Simd128LoadPairDeinterleaveOp_Kind) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_efc47(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<LoadOp_Kind>).turboshaft_call_Kind_ref_const_0bab7(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_ref_TransformKind_ref_i32_ref_71(
    v: *const LoadOp_Kind,
    vs: *const u8,
    vs_3: i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_T_i32_ref_71(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<LoadOp_Kind>).turboshaft_call_Kind_ref_const_0bab7(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_2f3a(
    v: MemoryRepresentation,
    vs: MemoryAccessKind,
    vs_3: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_T_RegisterRepresentation_ref_71(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<MemoryRepresentation>).call_MemoryRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_f0d5(
    v: *const MemoryRepresentation,
    vs: *const WriteBarrierKind,
    vs_3: *const __Cr_optional_15d95<u8>,
    vs_4: i32,
    vs_5: u8,
    vs_6: bool,
    vs_7: TrustedPointerTag,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_WriteBarrierKind_7e26(vs, vs_3, vs_4, vs_5, vs_6, vs_7),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<MemoryRepresentation>).call_MemoryRepresentation_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_beb9(
    v: *const MemoryRepresentation,
    vs: *const RegisterRepresentation,
    vs_3: i32,
    vs_4: u8,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_RegisterRepresentation_i32_u8(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<MemoryRepresentation>).call_MemoryRepresentation_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpEffects_bool(v: OpEffects, vs: bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bool(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<OpEffects>).call_OpEffects_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpEffects(v: OpEffects) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<OpEffects>).call_OpEffects_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpIndex_i32_81e0(
    v: *const OpIndex,
    vs: i32,
    vs_3: ModuleTypeIndex,
    vs_4: u8,
    vs_5: bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_ModuleTypeIndex_u8_bool(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(fast_hash_OpIndex).call(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_OpIndex(v: OpIndex) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), rt::zeroed!(fast_hash_OpIndex).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_62d7(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const bool,
    vs_4: BytecodeOffset,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_241f(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_83cd(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: __Cr_tuple_ae173,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_35db(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_bool_TrapId,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_a7ce(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a05f(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<bool>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_bool(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_T_71_2beb9<T: Copy>(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<*const T>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_6f89f::<T>(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_73fc(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_919a,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_04ff(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_879f(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_0317,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_2b5c(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5beb(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_c060,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_45bc(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_18f8(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_3f4e,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ed32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_559f(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_a1a0,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ac52(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3c7f(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_d707,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_dfe1(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f939(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_i32_i32_bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_9702(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f03d(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_i32_5ef2,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_35b9(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_56d2(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<i32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_i32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_T_71_f76a7<const N: usize>(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<__Cr_array_b7f31<u8, N>>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_28849::<N>(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_339a(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<u8>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_u8(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_cd11(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<u32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_u32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_8d91(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_usize_NameRef_d430,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_4253(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1123(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<usize>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_tuple_usize(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3f88(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_u16_RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ff6b(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f8f1(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_SharedFlag_bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b44f(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_6e70(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_c113(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f4e4(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Vector_Case_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_7da3(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_T_71_1b38f(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<u8>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_8e8dd(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3fc3(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_AllocationType_c697,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_32dc(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_T_71_3d527(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<u32>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_Vector_const_OpIndex_ref_T_71_56577(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d109(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_CreateArgumentsType_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_29d0(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_022b(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<Handle<FeedbackCell>>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_8d80(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9329(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Conversion_LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_a903(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_fa51(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<u16>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_8154(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_6ecc(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<TagRange>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_aee1(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_34cc(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_28dc,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b9c8(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_7351(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<ZoneCompactSet<MapRef>>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_2f3c(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c3cb(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_CheckForNull_SharedFlag,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_f5df(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5805(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<ElementsTransition>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b0c9(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3455(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<ElementsTransitionWithMultipleSources>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_a838(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5d5a(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<FeedbackSource>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_f84f(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_b67e(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_71b1,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_275c(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f1ef(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_NameRef_98d9,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ff17(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_0c40(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<i32>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_56f0(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_695d(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<WasmTypeCheckConfig>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_c6bd(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_tuple_Kind__e8d35(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_i32_ref_71(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f2d0(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_BinOp_b903,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_7d4a(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_8e23(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_BinOp_5d39,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b360(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_0186(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_BinOp_ValueType_f902,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_41be(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_914f(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Block_ptr_bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_6865(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_761e(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Block_ptr_3aa7,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_f197(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_05c1(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Block_ptr_Block_ptr_BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_0823(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_29d1(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_Assumption_ca6c,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_338a(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_85f4(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_587f,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_36be(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_43e5(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_27cb(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_tuple_Untag(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_UntaggedKind_InputAssumptions,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_ref_tuple_UntaggedKind_Inp(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_79c2(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_JSPrimitiveKind_FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_70c8(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_92da(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_JSPrimitiveKind_240d,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_edb8(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_d0d7(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_Kind_Kind_a4ecc,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_a926(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1c15(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_JSPrimitiveKind_e58c,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_6951(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_tuple_Kind__b6221(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_FloatRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_FloatRepres(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_tuple_Kind__03043(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_LazyDeoptOnThrow,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_LazyDeoptOn(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_ab3b(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_TrustedPointerTagRange_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_9ba9(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_37bf(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_2c52,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_ae90(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_262c(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_d70f,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_9cb5(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_05fb(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_Kind_Kind_86261,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_08a1(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_tuple_Kind__26005(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_TransformKind_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_TransformKi(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_7da5(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_AllocationType,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_d37d(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c776(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_NumericKind_FloatRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_913f(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c1b8(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_InputAssumptions,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_dcae(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1727(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_OpEffects_bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_6410(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_tuple_Kind__0e3b1(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_WordRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_WordReprese(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_dbce(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_01ab,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_c6bf(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_862b(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_dd07,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bbd7(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_561c(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_fbcc,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_37c3(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_2f5d(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_RegisterRepresentation_Type_bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_3857(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_2432(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<RegisterRepresentation>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_1d98(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn turboshaft_fast_hash_combine_Opcode_ref_Vector_const_OpIndex_ref_tuple_Kind__f51c1(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_u8,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_ref_tuple_Kind_u8_ref_71(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3072(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Mode_Kind_LaneKind_u8_i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_428a(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1156(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_u8_u8,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_3b92(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_5425(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_array_u8_16,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_a4cf(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_c1a9(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_b784,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_7956(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_74e9(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_3350,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_bfdc(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_e2bb(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_Kind_5b85,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_b6ff(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9850(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<ModuleTypeIndex>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_f646(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_bb41(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_ValueType_e5b7,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_c9a1(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_1ace(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const tuple_ValueType_TrapId,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_fced(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9b5f(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: *const __Cr_tuple_39ed7<ValueType>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_d78f(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_Vector_const_OpIndex_u32(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: u32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_u32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_e972(v: *const Opcode, vs: base_Vector_d161b<OpIndex>, vs_3: usize) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex_usize(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_fc42(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: BlockIndex,
    vs_4: bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_7183(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_9729(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: BlockIndex,
    vs_4: BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_0ce3(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_f805(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const BlockIndex,
    vs_4: *const BlockIndex,
    vs_5: base_Vector_02473<EffectHandler>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_8778(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_3ed2(
    v: *const Opcode,
    vs: base_Vector_d161b<OpIndex>,
    vs_3: BlockIndex,
    vs_4: BlockIndex,
    vs_5: BranchHint,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_aa54(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_a496(
    v: *const Opcode,
    vs: *const base_Vector_d161b<OpIndex>,
    vs_3: *const TSCallDescriptor,
    vs_4: OpEffects,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_af7c(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_Vector_const_OpIndex(v: *const Opcode, vs: base_Vector_d161b<OpIndex>) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Vector_const_OpIndex(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Opcode_V_Word32_bool(v: *const Opcode, vs: V<WordWithBits<32>>, vs_3: bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_V_Word32_bool(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_ref_WordRepresentation_ref_71(v: u8, vs: WordRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_WordRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_5297(v: *const RegisterRepresentation, vs: *const i8) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_668eb::<i8>(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation_i32_u8(
    v: *const RegisterRepresentation,
    vs: i32,
    vs_3: u8,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_u8(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_0caa(
    v: RegisterRepresentation,
    vs: *const StrongAlias<LazyDeoptOnThrowTag, bool>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_8109b::<LazyDeoptOnThrowTag>(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation_ref(v: RegisterRepresentation, vs: u8, vs_3: u8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_T_T_71(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_b665(
    v: *const RegisterRepresentation,
    vs: *const ConvertWordToSmiOrDeoptOp_InputInterpretation,
    vs_3: *const FeedbackSource,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_T_FeedbackSource_ref_71(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_aefc(
    v: RegisterRepresentation,
    vs: MemoryRepresentation,
    vs_3: MemoryAccessKind,
    vs_4: RegisterRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_2f3a(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ac73(
    v: RegisterRepresentation,
    vs: RegisterRepresentation,
    vs_3: TaggedBitcastOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_RegisterRepresentation_Kind(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7192(v: RegisterRepresentation, vs: RegisterRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_RegisterRepresentation(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation_Kind(
    v: RegisterRepresentation,
    vs: TaggedBitcastOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_efc47(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation_Type_bool(
    v: RegisterRepresentation,
    vs: *const Type,
    vs_3: bool,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Type_bool(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_RegisterRepresentation(v: RegisterRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<RegisterRepresentation>).call_RegisterRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_ref_u8_ref_71(v: u8, vs: u8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_u8(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_LaneKind_u8_i32(
    v: *const Simd128LaneMemoryOp_LaneKind,
    vs: *const u8,
    vs_3: i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_u8_i32(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Mode_Kind_LaneKind_u8_i32(
    v: *const Simd128LaneMemoryOp_Mode,
    vs: *const LoadOp_Kind,
    vs_3: *const Simd128LaneMemoryOp_LaneKind,
    vs_4: *const u8,
    vs_5: i32,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_Kind_LaneKind_u8_i32(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<bool>).call_Mode_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_u8_u8(v: Simd128ReplaceLaneOp_Kind, vs: u8, vs_3: u8) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_u8_u8(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_array_u8_16(
    v: *const Simd128ShuffleOp_Kind,
    vs: *const __Cr_array_b7f31<u8, 16>,
) -> usize {
    fast_hash_combine_usize(
        turboshaft_fast_hash_combine_T_71_7c6d7::<16>(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Case(v: SwitchOp_Case) -> usize {
    fast_hash_combine_usize(fast_hash_combine(), fast_hash_Case::call(&mut rt::zeroed!(fast_hash_Case), v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_TSCallDescriptor_OpEffects(v: *const TSCallDescriptor, vs: OpEffects) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_OpEffects(vs),
        fast_hash_TSCallDescriptor::call(&mut rt::zeroed!(fast_hash_TSCallDescriptor), v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_5492(
    v: *const TransitionAndStoreArrayElementOp_Kind,
    vs: *const MaybeHandle<Map>,
    vs_3: MaybeHandle<Map>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_MaybeHandle_Map_MaybeHandle_Map(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_681c(
    v: TryChangeOp_Kind,
    vs: FloatRepresentation,
    vs_3: WordRepresentation,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_9faa(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Type_bool(v: *const Type, vs: bool) -> usize {
    fast_hash_combine_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_Type).call(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_V_Word32_bool(v: V<WordWithBits<32>>, vs: bool) -> usize {
    fast_hash_combine_usize(fast_hash_combine_bool(vs), rt::zeroed!(fast_hash_V_Word32).call_V_Word32_ref(v))
}

#[inline(always)]
pub unsafe fn fast_hash_combine_Kind_c5ef(
    v: *const WordBinopDeoptOnOverflowOp_Kind,
    vs: *const WordRepresentation,
    vs_3: *const FeedbackSource,
    vs_4: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_7abd(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<u8>).turboshaft_call_T_const_820f9(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_7abd(
    v: *const WordRepresentation,
    vs: *const FeedbackSource,
    vs_3: CheckForMinusZeroMode,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_FeedbackSource_b604(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<WordRepresentation>).call_WordRepresentation_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_WordRepresentation(v: WordRepresentation) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<WordRepresentation>).call_WordRepresentation_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_5b9a(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_3: bool,
    vs_4: CheckForNull,
    vs_5: *const __Cr_optional_15d95<u8>,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_bool_9975(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ModuleTypeIndex>).call_ModuleTypeIndex_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_c568(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_3: CheckForNull,
    vs_4: *const __Cr_optional_15d95<u8>,
    vs_5: WriteBarrierKind,
    vs_6: StructSetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_CheckForNull_7ab3(vs, vs_3, vs_4, vs_5, vs_6),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ModuleTypeIndex>).call_ModuleTypeIndex_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_086d(
    v: *const ModuleTypeIndex,
    vs: i32,
    vs_3: CheckForNull,
    vs_4: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_i32_CheckForNull_e7c1(vs, vs_3, vs_4),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ModuleTypeIndex>).call_ModuleTypeIndex_ref(*v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex_u8_bool(v: ModuleTypeIndex, vs: u8, vs_3: bool) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_u8_bool(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ModuleTypeIndex>).call_ModuleTypeIndex_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ModuleTypeIndex(v: ModuleTypeIndex) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ModuleTypeIndex>).call_ModuleTypeIndex_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType_b9c8(
    v: ValueType,
    vs: *const StrongAlias<SharedFlagTag, bool>,
    vs_3: *const __Cr_optional_15d95<u8>,
    vs_4: WriteBarrierKind,
    vs_5: ArraySetOp_Kind,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_SharedFlag_0379(vs, vs_3, vs_4, vs_5),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ValueType>).call_ValueType_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType_f751(
    v: ValueType,
    vs: *const StrongAlias<SharedFlagTag, bool>,
    vs_3: AtomicMemoryOrder,
) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_SharedFlag_AtomicMemoryOrder(vs, vs_3),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ValueType>).call_ValueType_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType_TrapId(v: ValueType, vs: TrapId) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine_TrapId(vs),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ValueType>).call_ValueType_ref(v),
    )
}

#[inline(always)]
pub unsafe fn fast_hash_combine_ValueType(v: ValueType) -> usize {
    fast_hash_combine_usize(
        fast_hash_combine(),
        rt::zeroed!(turboshaft_fast_hash_0e7e9<ValueType>).call_ValueType_ref(v),
    )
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
    mut first: __wrap_iter<*const u8>,
    last: __wrap_iter<*const u8>,
) -> usize {
    let mut acc: usize = 0;
    while !__Cr_op_eq_T_T_1f82b::<u8>(first, last) {
        acc = fast_hash_combine_usize_u8(acc, *first.op_deref());
        __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut first);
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
pub struct turboshaft_fast_hash_03d61<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl turboshaft_fast_hash_03d61<base_Vector_d161b<OpIndex>> {
    #[inline(always)]
    pub unsafe fn call_Vector_const_OpIndex(self, v: base_Vector_d161b<OpIndex>) -> usize {
        fast_hash_range_const_OpIndex_ptr(v.begin(), v.end())
    }
}

impl turboshaft_fast_hash_03d61<base_Vector_02473<EffectHandler>> {
    #[inline(always)]
    pub unsafe fn call_Vector_EffectHandler(self, v: base_Vector_02473<EffectHandler>) -> usize {
        fast_hash_range_EffectHandler_ptr(v.begin(), v.end())
    }
}

impl turboshaft_fast_hash_03d61<base_Vector_02473<SwitchOp_Case>> {
    #[inline(always)]
    pub unsafe fn call(self, v: base_Vector_02473<SwitchOp_Case>) -> usize {
        fast_hash_range_Case_ptr(v.begin(), v.end())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_Handle_FeedbackCell {
    pub _empty: u8,
}

impl fast_hash_Handle_FeedbackCell {
    #[inline(always)]
    pub unsafe fn call(self, v: Handle<FeedbackCell>) -> usize {
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(v.base.address())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_hash_MaybeHandle_Map {
    pub _empty: u8,
}

impl fast_hash_MaybeHandle_Map {
    #[inline(always)]
    pub unsafe fn call(self, v: MaybeHandle<Map>) -> usize {
        rt::zeroed!(turboshaft_fast_hash_0e7e9<usize>).call_usize_ref(v.base.address())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct turboshaft_fast_hash_a0b11<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type fast_hash_array_u8_16 = turboshaft_fast_hash_a0b11<__Cr_array_b7f31<u8, 16>>;

pub type fast_hash_array_u8_32 = turboshaft_fast_hash_a0b11<__Cr_array_b7f31<u8, 32>>;

impl<const N: usize> turboshaft_fast_hash_a0b11<__Cr_array_b7f31<u8, N>> {
    #[inline(always)]
    pub unsafe fn call(self, v: *const __Cr_array_b7f31<u8, N>) -> usize {
        fast_hash_range___wrap_iter_const_u8_ptr(
            __Cr_array_b7f31::<u8, N>::begin_const(v),
            __Cr_array_b7f31::<u8, N>::end_const(v),
        )
    }
}
