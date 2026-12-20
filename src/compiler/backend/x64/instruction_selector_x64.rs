// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/instruction-selector-x64.cc

use crate::copies::src::base::overflowing_math::NegateWithWraparound_i32;
use crate::include::v8_internal::{Is64, kHeapObjectTag};
use crate::lib::__iterator::access::{__Cr_begin_T_23_a9371, __Cr_end_T_28_6c3bd};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, __optional_storage_base_7d5e};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::array::__Cr_array_b7f31;
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{
    AccessModeField, AddressingModeField, AtomicWidthField, BitField_AtomicMemoryOrder_27_1, BitField_SharedFlag_29_1,
    BitField_bool_29_1, BitField_i32_23_9, LaneSizeField, RecordWriteModeField, VectorLengthField, base_kShift_39a91,
    base_kShift_445f6, base_kShift_5b854, base_kShift_65137, base_kShift_ac8b2, base_kShift_c1c55, base_kShift_f0bc7,
};
use crate::src::base::bits::SignedAddOverflow32;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::base_Reversed_T_104_4e1c9;
use crate::src::base::logging::{FatalNoSecurityImpact, V8_Fatal, base_CmpEQImpl_T_T_424_b1995, kUnimplementedCodeMessage};
use crate::src::base::small_vector::{base_SmallVector_fb147, base_kInlineSize_c63ae};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::cpu_features::{AVX, AVX_VNNI, CpuFeatures, F16C, INTEL_ATOM, POPCNT, SSE4_1, SSE4_2};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{
    CanBeTaggedOrCompressedPointer, ElementSizeLog2Of, IsAnyCompressed, IsAnyTagged, MachineType,
    machine_representation, machine_semantic,
};
use crate::src::codegen::macro_assembler_base::MacroAssemblerBase;
use crate::src::codegen::register::ShouldPadArguments;
use crate::src::codegen::x64::assembler_x64::{
    UseApxCmovcc, UseAvx10_1, kRoundDown, kRoundToNearest, kRoundToZero, kRoundUp,
};
use crate::src::codegen::x64::register_x64::{rax, rcx, rdx, xmm0, xmm1};
use crate::src::common::globals::{kSimd128Size, kSimd256Size, kSystemPointerSize, kSystemPointerSizeLog2};
use crate::src::compiler::backend::instruction::{
    Constant, ImmediateOperand, Instruction, InstructionOperand, InstructionSequence,
};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, AtomicWidth, MemoryAccessMode, WriteBarrierKindToRecordWriteMode, atomic_width,
    kAVXFloat32Add, kAVXFloat32Cmp, kAVXFloat32Div, kAVXFloat32Mul, kAVXFloat32Sub, kAVXFloat64Add, kAVXFloat64Cmp,
    kAVXFloat64Div, kAVXFloat64Mul, kAVXFloat64Sub, kArchAbortCSADcheck, kArchAtomicStoreSkippedWriteBarrier,
    kArchAtomicStoreWithWriteBarrier, kArchNop, kArchPrepareCallCFunction, kArchSetStackPointer,
    kArchStackPointerGreaterThan, kArchStackSlot, kArchStoreSkippedWriteBarrier, kArchStoreTrustedSkippedWriteBarrier,
    kArchStoreTrustedWithWriteBarrier, kArchStoreWithWriteBarrier, kArchTruncateDoubleToI, kAtomicAddInt16,
    kAtomicAddInt8, kAtomicAddUint16, kAtomicAddUint8, kAtomicAddWord32, kAtomicAndInt16, kAtomicAndInt8,
    kAtomicAndUint16, kAtomicAndUint8, kAtomicAndWord32, kAtomicCompareExchangeInt16, kAtomicCompareExchangeInt8,
    kAtomicCompareExchangeUint16, kAtomicCompareExchangeUint8, kAtomicCompareExchangeWithWriteBarrier,
    kAtomicCompareExchangeWord32, kAtomicExchangeInt16, kAtomicExchangeInt8, kAtomicExchangeUint16,
    kAtomicExchangeUint8, kAtomicExchangeWithWriteBarrier, kAtomicExchangeWord32, kAtomicOrInt16, kAtomicOrInt8,
    kAtomicOrUint16, kAtomicOrUint8, kAtomicOrWord32, kAtomicStoreWord16, kAtomicStoreWord32, kAtomicStoreWord8,
    kAtomicSubInt16, kAtomicSubInt8, kAtomicSubUint16, kAtomicSubUint8, kAtomicSubWord32, kAtomicXorInt16,
    kAtomicXorInt8, kAtomicXorUint16, kAtomicXorUint8, kAtomicXorWord32, kEqual, kIsNotNaN, kMemoryAccessDirect,
    kMemoryAccessTrapping, kMode_M1, kMode_M1I, kMode_M2, kMode_M2I, kMode_M4, kMode_M4I, kMode_M8, kMode_M8I,
    kMode_MCR, kMode_MCRI, kMode_MR, kMode_MR1, kMode_MR1I, kMode_MR2, kMode_MR2I, kMode_MR4, kMode_MR4I, kMode_MR8,
    kMode_MR8I, kMode_MRI, kMode_None, kMode_Root, kNotEqual, kOverflow, kSSEFloat16RawBitsToFloat64, kSSEFloat32Add,
    kSSEFloat32Cmp, kSSEFloat32Div, kSSEFloat32Max, kSSEFloat32Min, kSSEFloat32Mul, kSSEFloat32Round, kSSEFloat32Sqrt,
    kSSEFloat32Sub, kSSEFloat32ToFloat64, kSSEFloat32ToInt32, kSSEFloat32ToInt64, kSSEFloat32ToUint32,
    kSSEFloat32ToUint64, kSSEFloat64Add, kSSEFloat64Cmp, kSSEFloat64Div, kSSEFloat64ExtractHighWord32,
    kSSEFloat64ExtractLowWord32, kSSEFloat64InsertHighWord32, kSSEFloat64InsertLowWord32, kSSEFloat64Max,
    kSSEFloat64Min, kSSEFloat64Mod, kSSEFloat64Mul, kSSEFloat64Round, kSSEFloat64SilenceNaN, kSSEFloat64Sqrt,
    kSSEFloat64Sub, kSSEFloat64ToFloat16RawBits, kSSEFloat64ToFloat32, kSSEFloat64ToInt32, kSSEFloat64ToInt64,
    kSSEFloat64ToUint32, kSSEFloat64ToUint64, kSSEInt32ToFloat32, kSSEInt32ToFloat64, kSSEInt64ToFloat32,
    kSSEInt64ToFloat64, kSSEUint32ToFloat32, kSSEUint32ToFloat64, kSSEUint64ToFloat32, kSSEUint64ToFloat64,
    kSignedLessThan, kSignedLessThanOrEqual, kStackPointerGreaterThanCondition, kUnorderedEqual, kUnsignedGreaterThan,
    kUnsignedGreaterThanOrEqual, kUnsignedLessThan, kUnsignedLessThanOrEqual, kX64Add, kX64Add128, kX64Add32,
    kX64Add64_3, kX64And, kX64And32, kX64BitcastDL, kX64BitcastFI, kX64BitcastIF, kX64BitcastLD, kX64Blendvpd,
    kX64Blendvps, kX64Bswap, kX64Bswap32, kX64Cmp, kX64Cmp16, kX64Cmp32, kX64Cmp8, kX64Cvttpd2dq, kX64Cvttps2dq,
    kX64ExtractF128, kX64F16x8DemoteF32x4Zero, kX64F16x8DemoteF64x2Zero, kX64F16x8Qfma, kX64F16x8Qfms, kX64F16x8Round,
    kX64F16x8SConvertI16x8, kX64F16x8UConvertI16x8, kX64F32x4DemoteF64x2Zero, kX64F32x4PromoteLowF16x8, kX64F32x4Qfma,
    kX64F32x4Qfms, kX64F32x4Round, kX64F32x4SConvertI32x4, kX64F32x4UConvertI32x4, kX64F32x8Pmax, kX64F32x8Pmin,
    kX64F32x8Qfma, kX64F32x8Qfms, kX64F32x8Round, kX64F32x8SConvertI32x8, kX64F32x8UConvertI32x8,
    kX64F64x2ConvertLowI32x4S, kX64F64x2ConvertLowI32x4U, kX64F64x2PromoteLowF32x4, kX64F64x2Qfma, kX64F64x2Qfms,
    kX64F64x2Round, kX64F64x4Pmax, kX64F64x4Pmin, kX64F64x4Qfma, kX64F64x4Qfms, kX64FAbs, kX64FAdd, kX64FDiv, kX64FEq,
    kX64FExtractLane, kX64FLe, kX64FLt, kX64FMax, kX64FMin, kX64FMul, kX64FNe, kX64FNeg, kX64FReplaceLane, kX64FSplat,
    kX64FSqrt, kX64FSub, kX64Float32Abs, kX64Float32Neg, kX64Float64Abs, kX64Float64Neg, kX64I16x16DotI8x32I7x32S,
    kX64I16x16ExtAddPairwiseI8x32S, kX64I16x16ExtAddPairwiseI8x32U, kX64I16x16ExtMulI8x16S, kX64I16x16ExtMulI8x16U,
    kX64I16x16SConvertI32x8, kX64I16x16SConvertI8x16, kX64I16x16UConvertI32x8, kX64I16x16UConvertI8x16,
    kX64I16x8DotI8x16I7x16S, kX64I16x8ExtAddPairwiseI8x16S, kX64I16x8ExtAddPairwiseI8x16U, kX64I16x8ExtMulHighI8x16S,
    kX64I16x8ExtMulHighI8x16U, kX64I16x8ExtMulLowI8x16S, kX64I16x8ExtMulLowI8x16U, kX64I16x8Q15MulRSatS,
    kX64I16x8RelaxedQ15MulRS, kX64I16x8SConvertF16x8, kX64I16x8SConvertI32x4, kX64I16x8SConvertI8x16High,
    kX64I16x8SConvertI8x16Low, kX64I16x8UConvertF16x8, kX64I16x8UConvertI32x4, kX64I16x8UConvertI8x16High,
    kX64I16x8UConvertI8x16Low, kX64I32X4ShiftZeroExtendI8x16, kX64I32x4DotI16x8S, kX64I32x4DotI8x16I7x16AddS,
    kX64I32x4ExtAddPairwiseI16x8S, kX64I32x4ExtAddPairwiseI16x8U, kX64I32x4ExtMulHighI16x8S, kX64I32x4ExtMulHighI16x8U,
    kX64I32x4ExtMulLowI16x8S, kX64I32x4ExtMulLowI16x8U, kX64I32x4SConvertF32x4, kX64I32x4SConvertI16x8High,
    kX64I32x4SConvertI16x8Low, kX64I32x4TruncF32x4U, kX64I32x4TruncF64x2UZero, kX64I32x4TruncSatF64x2SZero,
    kX64I32x4TruncSatF64x2UZero, kX64I32x4UConvertF32x4, kX64I32x4UConvertI16x8High, kX64I32x4UConvertI16x8Low,
    kX64I32x8DotI16x16S, kX64I32x8DotI8x32I7x32AddS, kX64I32x8ExtAddPairwiseI16x16S, kX64I32x8ExtAddPairwiseI16x16U,
    kX64I32x8ExtMulI16x8S, kX64I32x8ExtMulI16x8U, kX64I32x8SConvertF32x8, kX64I32x8SConvertI16x8, kX64I32x8TruncF32x8U,
    kX64I32x8UConvertF32x8, kX64I32x8UConvertI16x8, kX64I64x2ExtMulHighI32x4S, kX64I64x2ExtMulHighI32x4U,
    kX64I64x2ExtMulLowI32x4S, kX64I64x2ExtMulLowI32x4U, kX64I64x2SConvertI32x4High, kX64I64x2SConvertI32x4Low,
    kX64I64x2UConvertI32x4High, kX64I64x2UConvertI32x4Low, kX64I64x4ExtMulI32x4S, kX64I64x4ExtMulI32x4U,
    kX64I64x4SConvertI32x4, kX64I64x4UConvertI32x4, kX64I8x16Popcnt, kX64I8x16SConvertI16x8, kX64I8x16Shuffle,
    kX64I8x16Swizzle, kX64I8x16UConvertI16x8, kX64I8x32SConvertI16x16, kX64I8x32UConvertI16x16, kX64IAbs, kX64IAdd,
    kX64IAddSatS, kX64IAddSatU, kX64IAllTrue, kX64IBitMask, kX64IEq, kX64IExtractLane, kX64IExtractLaneS, kX64IGeS,
    kX64IGeU, kX64IGtS, kX64IGtU, kX64IMaxS, kX64IMaxU, kX64IMinS, kX64IMinU, kX64IMul, kX64INe, kX64INeg,
    kX64IRoundingAverageU, kX64IShl, kX64IShrS, kX64IShrU, kX64ISplat, kX64ISub, kX64ISubSatS, kX64ISubSatU, kX64Idiv,
    kX64Idiv32, kX64Imul, kX64Imul32, kX64ImulHigh32, kX64ImulWide, kX64InsertI128, kX64Lea, kX64Lea32, kX64Lzcnt,
    kX64Lzcnt32, kX64MFence, kX64Maxpd, kX64Maxph, kX64Maxps, kX64Minpd, kX64Minph, kX64Minps, kX64Movb, kX64Movdqu,
    kX64Movdqu256, kX64Movl, kX64Movq, kX64MovqCompressTagged, kX64MovqDecodeSandboxedPointer,
    kX64MovqDecompressProtected, kX64MovqDecompressTagged, kX64MovqDecompressTaggedSigned,
    kX64MovqEncodeSandboxedPointer, kX64MovqStoreTrustedPointer, kX64Movsd, kX64Movsh, kX64Movss, kX64Movsxbl,
    kX64Movsxbq, kX64Movsxlq, kX64Movsxwl, kX64Movsxwq, kX64Movw, kX64Movzxbl, kX64Movzxbq, kX64Movzxwl, kX64Movzxwq,
    kX64Neg, kX64Neg32, kX64Not, kX64Not32, kX64Or, kX64Or32, kX64Pblendvb, kX64Peek, kX64Pextrb, kX64Pextrw,
    kX64Pinsrb, kX64Pinsrd, kX64Pinsrq, kX64Pinsrw, kX64Poke, kX64Popcnt, kX64Popcnt32, kX64Push, kX64Rol, kX64Rol32,
    kX64Ror, kX64Ror32, kX64S128Const, kX64S128Load16Splat, kX64S128Load16x4S, kX64S128Load16x4U, kX64S128Load32Splat,
    kX64S128Load32x2S, kX64S128Load32x2U, kX64S128Load64Splat, kX64S128Load8Splat, kX64S128Load8x8S, kX64S128Load8x8U,
    kX64S128Store32Lane, kX64S128Store64Lane, kX64S16x8Blend, kX64S16x8Dup, kX64S16x8HalfShuffle1,
    kX64S16x8HalfShuffle2, kX64S256Const, kX64S256Load16Splat, kX64S256Load16x8S, kX64S256Load16x8U,
    kX64S256Load32Splat, kX64S256Load32x4S, kX64S256Load32x4U, kX64S256Load64Splat, kX64S256Load8Splat,
    kX64S256Load8x16S, kX64S256Load8x16U, kX64S256Load8x8U, kX64S32x4Rotate, kX64S32x4Shuffle, kX64S32x4Swizzle,
    kX64S32x8UnpackHigh, kX64S32x8UnpackLow, kX64S8x16Alignr, kX64S8x16Dup, kX64SAllOnes, kX64SAnd, kX64SAndNot,
    kX64SNot, kX64SOr, kX64SSelect, kX64SXor, kX64SZero, kX64Sar, kX64Sar32, kX64Shl, kX64Shl32, kX64Shr, kX64Shr32,
    kX64Shufps, kX64Sub, kX64Sub128, kX64Sub32, kX64Test, kX64Test16, kX64Test32, kX64Test8, kX64Tzcnt, kX64Tzcnt32,
    kX64Udiv, kX64Udiv32, kX64UmulHigh32, kX64UmulWide, kX64V128AnyTrue, kX64Vpshufd, kX64Word64AtomicAddUint64,
    kX64Word64AtomicAndUint64, kX64Word64AtomicCompareExchangeUint64, kX64Word64AtomicExchangeUint64,
    kX64Word64AtomicOrUint64, kX64Word64AtomicStoreWord64, kX64Word64AtomicSubUint64, kX64Word64AtomicXorUint64,
    kX64Xor, kX64Xor32, lane_size, record_write_mode, vector_length,
};
use crate::src::compiler::backend::instruction_selector::{
    FlagsContinuation, InstructionSelector, InstructionSelector_LoadView, InstructionSelector_SimdShuffleView,
    InstructionSelector_StoreView, PushParameter,
};
use crate::src::compiler::backend::instruction_selector_impl::{
    OperandGenerator, OperandGenerator_RegisterUseKind, SwitchInfo, operand_generator_register_use_kind,
};
use crate::src::compiler::backend::simd_shuffle::{ShuffleEntry_16_void, SimdShuffle, SimdSwizzle};
use crate::src::compiler::frame::Frame;
use crate::src::compiler::globals::{MemoryAccessKind, memory_access_kind};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements, MachineOperatorBuilder_Flag,
    StoreRepresentation, op_or,
};
use crate::src::compiler::node_matchers::{DisplacementMode, kNegativeDisplacement, kPositiveDisplacement};
use crate::src::compiler::turboshaft::graph::Graph;
use crate::src::compiler::turboshaft::index::{
    Any, Float, OpIndex, OptionalOpIndex, OptionalV, UntaggedUnion, V, V_AnyOrNone, Word, WordWithBits,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationConfiguration;
use crate::src::compiler::turboshaft::operation_matcher::{
    OperationMatcher, OptionMatch, ValueMatch_Word32_1, ValueMatch_Word64_1,
};
use crate::src::compiler::turboshaft::operations::{
    AbortCSADcheckOp, AtomicRMWOp, BitcastWord32PairToFloat64Op, ChangeOp, ComparisonOp, ConstantOp, FloatBinopOp,
    FloatUnaryOp, LoadOp, LoadRootRegisterOp, MemoryBarrierOp, OpMaskT_ChangeOp_0baf, OpMaskT_ChangeOp_8732,
    OpMaskT_ChangeOp_da8f, OpMaskT_FloatUnaryOp_bdfe, OpMaskT_ShiftOp_371d, OpMaskT_ShiftOp_fdb1,
    OpMaskT_Simd256UnaryOp_8bf3, OpMaskT_TaggedBitcastOp_190f, OpMaskT_WordBinopOp_37fe, OpMaskT_WordBinopOp_9473,
    OpMaskT_WordBinopOp_9616, OpMaskT_WordBinopOp_ea70, OpMaskT_ad4c, Operation, OperationT, OverflowCheckedBinopOp,
    ParameterOp, PhiOp, ProjectionOp, SetStackPointerOp, ShiftOp, Simd128BinopOp, Simd128ConstantOp,
    Simd128ExtractLaneOp, Simd128LaneMemoryOp, Simd128LoadTransformOp, Simd128ReplaceLaneOp, Simd128ShiftOp,
    Simd128SplatOp, Simd128TernaryOp, Simd128TestOp, Simd128UnaryOp, Simd256BinopOp, Simd256ConstantOp,
    Simd256Extract128LaneOp, Simd256LoadTransformOp, Simd256ShufdOp, Simd256ShufpsOp, Simd256SplatOp, Simd256TernaryOp,
    Simd256UnaryOp, Simd256UnpackOp, SimdPack128To256Op, StackPointerGreaterThanOp, StackSlotOp, StoreOp, SwitchOp,
    TaggedBitcastOp, TryChangeOp, Word64Add3Op, Word64AddSub128BinopOp, Word64MulWideOp, WordBinopOp, WordUnaryOp,
    comparison_op_kind, constant_op_kind, opcode, opcode_, overflow_checked_binop_op_kind, shift_op_kind,
    simd128_binop_op_kind, simd128_lane_memory_op_lane_kind, simd128_load_transform_op_transform_kind,
    simd128_unary_op_kind, simd256_load_transform_op_transform_kind, simd256_unpack_op_kind, turboshaft_mask_4d841,
    turboshaft_mask_73b94, turboshaft_mask_93ab5, turboshaft_mask_dc9b0, word_binop_op_kind,
};
use crate::src::compiler::turboshaft::representations::{
    MemoryRepresentation, RegisterRepresentation, WordRepresentation, op_eq, op_eq_MaybeRegisterRepresentation, op_ne,
    op_ne_MaybeRegisterRepresentation,
};
use crate::src::compiler::write_barrier_kind::{kFullWriteBarrier, kNoWriteBarrier, kSkippedWriteBarrier};
use crate::src::copies::base::logging::CmpEQImpl_isize_i32;
use crate::src::copies::lib::__algorithm::all_of::{
    __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_c654e,
    __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_e43a5,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::src::roots::roots::{RootIndex, RootsTable};
use crate::src::utils::utils::is_int32;
use crate::src::zone::zone_containers::ZoneVector;

// using OpIndex;
// using OptionalOpIndex;

pub unsafe fn IsCompressed(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    if !node.valid() {
        return false;
    }
    if InstructionSelector::is_load(selector, node) {
        let load = InstructionSelector::load_view(selector, node);
        return InstructionSelector_LoadView::loaded_rep(&raw const load).IsCompressed();
    } else {
        let phi = (*selector)
            .base
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<PhiOp, { OperationT::<PhiOp>::turboshaft_opcode_bc690 }>(
                V_AnyOrNone::new_OpIndex(node),
            );
        if !phi.is_null() {
            let phi_rep = (*phi).rep.base.machine_representation();
            return phi_rep == machine_representation::kCompressed
                || phi_rep == machine_representation::kCompressedPointer;
        }
    }
    false
}

/// TODO(dmercadier): consider taking a DisplacementMode as input so that we can
/// be more permissive towards min_int.
pub unsafe fn ValueFitsIntoImmediate(value: isize) -> bool {
    // int32_t min will overflow if displacement mode is kNegativeDisplacement.
    let kImmediateMin = (i32::MIN + 1) as isize;
    let kImmediateMax = i32::MAX as isize;
    const { assert!((i32::MIN + 1) as isize == LoadStoreSimplificationConfiguration::kMinOffset as isize) };
    const { assert!(i32::MAX as isize == LoadStoreSimplificationConfiguration::kMaxOffset as isize) };
    kImmediateMin <= value && value <= kImmediateMax
}

pub unsafe fn CanBeImmediate(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    // TODO(dmercadier): this is not in sync with GetImmediateIntegerValue, which
    // is surprising because we often use the pattern
    // `if (CanBeImmediate()) { GetImmediateIntegerValue }`. We should make sure
    // that both functions are in sync.
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    if !Operation::turboshaft_Is_const_1005_d8ecd::<{ opcode_ }>(op) {
        return false;
    }
    let constant = Operation::Cast_const::<ConstantOp>(op);
    match (*constant).kind {
        constant_op_kind::kCompressedHeapObject => {
            // For builtin code we need static roots
            let roots_table = Isolate::roots_table(InstructionSelector::isolate(selector)) as *const RootsTable;
            let mut root_index: RootIndex = 0;
            let value = ConstantOp::handle(constant);
            if RootsTable::IsRootHandle_HeapObject(roots_table, value, &raw mut root_index) {
                return RootsTable::IsReadOnly(root_index);
            }
            false
        }
        constant_op_kind::kWord32 => {
            let value = ConstantOp::word32(constant) as i32;
            // int32_t min will overflow if displacement mode is
            // kNegativeDisplacement.
            value != i32::MIN
        }
        constant_op_kind::kWord64 => {
            let value = ConstantOp::word64(constant) as isize;
            ValueFitsIntoImmediate(value)
        }
        constant_op_kind::kSmi => {
            if Is64() {
                let value = ConstantOp::smi(constant).base.ptr() as isize;
                ValueFitsIntoImmediate(value)
            } else {
                let value = ConstantOp::smi(constant).base.ptr() as i32;
                // int32_t min will overflow if displacement mode is
                // kNegativeDisplacement.
                value != i32::MIN
            }
        }
        constant_op_kind::kNumber => ConstantOp::number(constant).get_bits() == 0,
        _ => false,
    }
}

pub unsafe fn GetImmediateIntegerValue(selector: *mut InstructionSelector, node: OpIndex) -> i32 {
    let constant = Operation::Cast_const::<ConstantOp>((*selector).base.Get(V_AnyOrNone::new_OpIndex(node)));
    match (*constant).kind {
        constant_op_kind::kWord32 => ConstantOp::word32(constant) as i32,
        constant_op_kind::kWord64 => ConstantOp::word64(constant) as i32,
        constant_op_kind::kSmi => ConstantOp::smi(constant).base.ptr() as i32,
        constant_op_kind::kNumber => 0,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScaledIndexMatch {
    pub base: OpIndex,
    pub index: OpIndex,
    pub scale: i32,
}

impl ScaledIndexMatch {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: OpIndex::new(), index: OpIndex::new(), scale: 0 } }
}

pub unsafe fn MatchScaledIndex(
    selector: *mut InstructionSelector,
    node: OpIndex,
    index: *mut OpIndex,
    scale: *mut i32,
    power_of_two_plus_one: *mut bool,
) -> bool {
    let MatchScaleConstant = MatchScaledIndex_Lambda { _empty: 0 };
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
        WordBinopOp,
        { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
    >(op);
    if !binop.is_null() {
        if (*binop).kind != word_binop_op_kind::kMul {
            return false;
        }
        if MatchScaledIndex_Lambda::call(
            &raw const MatchScaleConstant,
            (*selector).base.Get(V_AnyOrNone::new_T::<Word>(WordBinopOp::right_Word(binop))),
            scale,
            power_of_two_plus_one,
        ) {
            *index = WordBinopOp::left_Word(binop).base;
            return true;
        }
        if MatchScaledIndex_Lambda::call(
            &raw const MatchScaleConstant,
            (*selector).base.Get(V_AnyOrNone::new_T::<Word>(WordBinopOp::left_Word(binop))),
            scale,
            power_of_two_plus_one,
        ) {
            *index = WordBinopOp::right_Word(binop).base;
            return true;
        }
        return false;
    } else {
        let shift = Operation::turboshaft_TryCast_const_1024_c504d::<
            ShiftOp,
            { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
        >(op);
        if !shift.is_null() {
            if (*shift).kind != shift_op_kind::kShiftLeft {
                return false;
            }
            let mut scale_value: isize = 0;
            if (*selector).base.MatchSignedIntegralConstant(
                V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(shift)),
                &raw mut scale_value,
            ) {
                if scale_value < 0 || scale_value > 3 {
                    return false;
                }
                *index = ShiftOp::left::<Word>(shift).base;
                *scale = scale_value as i32;
                if !power_of_two_plus_one.is_null() {
                    *power_of_two_plus_one = false;
                }
                return true;
            }
        }
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchScaledIndex_Lambda {
    pub _empty: u8,
}

impl MatchScaledIndex_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, op: *const Operation, scale: *mut i32, plus_one: *mut bool) -> bool {
        let constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(op);
        if constant.is_null() {
            return false;
        }
        if (*constant).kind != constant_op_kind::kWord32 && (*constant).kind != constant_op_kind::kWord64 {
            return false;
        }
        let value = ConstantOp::integral(constant);
        if !plus_one.is_null() {
            *plus_one = false;
        }
        if value == 1 {
            *scale = 0;
            return true;
        }
        if value == 2 {
            *scale = 1;
            return true;
        }
        if value == 4 {
            *scale = 2;
            return true;
        }
        if value == 8 {
            *scale = 3;
            return true;
        }
        if plus_one.is_null() {
            return false;
        }
        *plus_one = true;
        if value == 3 {
            *scale = 1;
            return true;
        }
        if value == 5 {
            *scale = 2;
            return true;
        }
        if value == 9 {
            *scale = 3;
            return true;
        }
        false
    }
}

pub unsafe fn TryMatchScaledIndex(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> __Cr_optional_15d95<ScaledIndexMatch> {
    let mut match_ = ScaledIndexMatch::new();
    let mut plus_one = false;
    if MatchScaledIndex(
        selector,
        node,
        &raw mut match_.index,
        &raw mut match_.scale,
        if allow_power_of_two_plus_one { &raw mut plus_one } else { std::ptr::null_mut::<bool>() },
    ) {
        match_.base = if plus_one { match_.index } else { OpIndex::new() };
        return __Cr_optional_15d95::<ScaledIndexMatch>::__Cr_new_T_389_124fd(match_);
    }
    __Cr_optional_15d95::<ScaledIndexMatch>::__Cr_new_nullopt_t_7c9c5(nullopt)
}

pub unsafe fn TryMatchScaledIndex32(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> __Cr_optional_15d95<ScaledIndexMatch> {
    TryMatchScaledIndex(selector, node, allow_power_of_two_plus_one)
}

pub unsafe fn TryMatchScaledIndex64(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_power_of_two_plus_one: bool,
) -> __Cr_optional_15d95<ScaledIndexMatch> {
    TryMatchScaledIndex(selector, node, allow_power_of_two_plus_one)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseWithScaledIndexAndDisplacementMatch {
    pub base: OpIndex,
    pub index: OpIndex,
    pub scale: i32,
    pub displacement: isize,
    pub displacement_mode: DisplacementMode,
}

impl BaseWithScaledIndexAndDisplacementMatch {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: OpIndex::new(),
            index: OpIndex::new(),
            scale: 0,
            displacement: 0,
            displacement_mode: kPositiveDisplacement,
        }
    }
}

pub unsafe fn TryMatchBaseWithScaledIndexAndDisplacement64(
    selector: *mut InstructionSelector,
    node: OpIndex,
) -> __Cr_optional_15d95<BaseWithScaledIndexAndDisplacementMatch> {
    // The BaseWithIndexAndDisplacementMatcher canonicalizes the order of
    // displacements and scale factors that are used as inputs, so instead of
    // enumerating all possible patterns by brute force, checking for node
    // clusters using the following templates in the following order suffices
    // to find all of the interesting cases (S = index * scale, B = base
    // input, D = displacement input):
    //
    // (S + (B + D))
    // (S + (B + B))
    // (S + D)
    // (S + B)
    // ((S + D) + B)
    // ((S + B) + D)
    // ((B + D) + B)
    // ((B + B) + D)
    // (B + D)
    // (B + B)
    let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
    result.displacement_mode = kPositiveDisplacement;
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    let load =
        Operation::turboshaft_TryCast_const_1024_c504d::<LoadOp, { OperationT::<LoadOp>::turboshaft_opcode_52898 }>(op);
    if !load.is_null() {
        result.base = LoadOp::base(load);
        result.index = LoadOp::index(load).value_or_invalid();
        result.scale = (*load).element_size_log2 as i32;
        result.displacement = (*load).offset as isize;
        if (*load).kind.tagged_base() {
            result.displacement = result.displacement.wrapping_sub(kHeapObjectTag as isize);
        }
        return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(&raw mut result);
    } else {
        let store = Operation::turboshaft_TryCast_const_1024_c504d::<
            StoreOp,
            { OperationT::<StoreOp>::turboshaft_opcode_41cbd },
        >(op);
        if !store.is_null() {
            result.base = StoreOp::base(store);
            result.index = StoreOp::index(store).value_or_invalid();
            result.scale = (*store).element_size_log2 as i32;
            result.displacement = (*store).offset as isize;
            if (*store).kind.tagged_base() {
                result.displacement = result.displacement.wrapping_sub(kHeapObjectTag as isize);
            }
            return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                &raw mut result,
            );
        } else if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<WordBinopOp>::turboshaft_opcode_1c39e }>(
            op,
        ) {
            // Nothing to do here, fall into the case below.
        } else {
            let lane_op = Operation::turboshaft_TryCast_const_1024_c504d::<
                Simd128LaneMemoryOp,
                { OperationT::<Simd128LaneMemoryOp>::turboshaft_opcode_b90c7 },
            >(op);
            if !lane_op.is_null() {
                result.base = Simd128LaneMemoryOp::base(lane_op);
                result.index = Simd128LaneMemoryOp::index(lane_op);
                result.scale = 0;
                result.displacement = 0;
                if (*lane_op).kind.tagged_base() {
                    result.displacement = result.displacement.wrapping_sub(kHeapObjectTag as isize);
                }
                return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                    &raw mut result,
                );
            } else {
                let load_transform_128 = Operation::turboshaft_TryCast_const_1024_c504d::<
                    Simd128LoadTransformOp,
                    { OperationT::<Simd128LoadTransformOp>::turboshaft_opcode_61530 },
                >(op);
                if !load_transform_128.is_null() {
                    result.base = Simd128LoadTransformOp::base(load_transform_128).base;
                    if CanBeImmediate(selector, Simd128LoadTransformOp::index(load_transform_128).base) {
                        result.index = OpIndex::new();
                        result.displacement =
                            GetImmediateIntegerValue(selector, Simd128LoadTransformOp::index(load_transform_128).base)
                                as isize;
                    } else {
                        result.index = Simd128LoadTransformOp::index(load_transform_128).base;
                        result.displacement = 0;
                    }
                    result.scale = 0;
                    return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                        &raw mut result,
                    );
                } else {
                    let load_transform_256 = Operation::turboshaft_TryCast_const_1024_c504d::<
                        Simd256LoadTransformOp,
                        { OperationT::<Simd256LoadTransformOp>::turboshaft_opcode_62435 },
                    >(op);
                    if !load_transform_256.is_null() {
                        result.base = Simd256LoadTransformOp::base(load_transform_256).base;
                        result.index = Simd256LoadTransformOp::index(load_transform_256).base;
                        result.scale = 0;
                        result.displacement = 0;
                        return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                            &raw mut result,
                        );
                    } else {
                        return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_nullopt_t_7c9c5(nullopt);
                    }
                }
            }
        }
    }
    let binop = Operation::Cast_const::<WordBinopOp>(op);
    let left = WordBinopOp::left_Word(binop).base;
    let right = WordBinopOp::right_Word(binop).base;
    TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop(
        selector,
        left,
        right,
        WordBinopOp::IsCommutative_const(binop),
    )
}

pub unsafe fn TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop(
    mut selector: *mut InstructionSelector,
    left: OpIndex,
    right: OpIndex,
    is_commutative: bool,
) -> __Cr_optional_15d95<BaseWithScaledIndexAndDisplacementMatch> {
    // In the comments of this function, the following letters have the following
    // meaning:
    //
    //   S: scaled index. That is, "OpIndex * constant" or "OpIndex << constant",
    //      where "constant" is a small power of 2 (1, 2, 4, 8 for the
    //      multiplication, 0, 1, 2 or 3 for the shift). The "constant" is called
    //      "scale" in the BaseWithScaledIndexAndDisplacementMatch struct that is
    //      returned.
    //
    //   B: base. Just a regular OpIndex.
    //
    //   D: displacement. An integral constant.

    // Helper to check (S + ...)
    let match_S_plus =
        TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_377 { selector: &raw mut selector };
    // Helper to check ((S + ...) + ...)
    let mut match_S_plus_plus =
        TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_435 { selector: &raw mut selector };
    // Helper to check ((... + ...) + ...)
    let match_plus_plus = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_470 {
        selector: &raw mut selector,
        match_S_plus_plus: &raw mut match_S_plus_plus,
    };
    // Check (S + ...)
    let mut maybe_res =
        TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_377::call(&raw const match_S_plus, left, right);
    if __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_to_bool_const_7821f(&raw const maybe_res) {
        return maybe_res;
    }
    if is_commutative {
        // Check (... + S)
        maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_377::call(
            &raw const match_S_plus,
            right,
            left,
        );
        if __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_to_bool_const_7821f(
            &raw const maybe_res,
        ) {
            return maybe_res;
        }
    }
    // Check ((... + ...) + ...)
    maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_470::call(
        &raw const match_plus_plus,
        left,
        right,
    );
    if __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_to_bool_const_7821f(&raw const maybe_res) {
        return maybe_res;
    }
    if is_commutative {
        // Check (... + (... + ...))
        maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_470::call(
            &raw const match_plus_plus,
            right,
            left,
        );
        if __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_to_bool_const_7821f(
            &raw const maybe_res,
        ) {
            return maybe_res;
        }
    }
    let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
    result.displacement_mode = kPositiveDisplacement;
    // Check (B + D)
    if (*selector).base.MatchSignedIntegralConstant(V::<Any>::new_OpIndex(right), &raw mut result.displacement) {
        result.base = left;
        return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(&raw mut result);
    }
    // Treat as (B + B) and use index as left B.
    result.index = left;
    result.base = right;
    __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(&raw mut result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_377 {
    pub selector: *mut *mut InstructionSelector,
}

impl TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_377 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: OpIndex,
        right: OpIndex,
    ) -> __Cr_optional_15d95<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = kPositiveDisplacement;
        // Check (S + ...)
        if MatchScaledIndex(
            *(*this).selector,
            left,
            &raw mut result.index,
            &raw mut result.scale,
            std::ptr::null_mut::<bool>(),
        ) {
            result.displacement_mode = kPositiveDisplacement;
            // Check (S + (... binop ...))
            let right_binop = Operation::turboshaft_TryCast_const_1024_c504d::<
                WordBinopOp,
                { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
            >((**(*this).selector).base.Get(V_AnyOrNone::new_OpIndex(right)));
            if !right_binop.is_null() {
                // Check (S + (B - D))
                if (*right_binop).kind == word_binop_op_kind::kSub {
                    if !(**(*this).selector).base.MatchSignedIntegralConstant(
                        V::<Any>::new_T::<Word>(WordBinopOp::right_Word(right_binop)),
                        &raw mut result.displacement,
                    ) {
                        return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_nullopt_t_7c9c5(nullopt);
                    }
                    result.base = WordBinopOp::left_Word(right_binop).base;
                    result.displacement_mode = kNegativeDisplacement;
                    return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                        &raw mut result,
                    );
                }
                // Check (S + (... + ...))
                if (*right_binop).kind == word_binop_op_kind::kAdd {
                    if (**(*this).selector).base.MatchSignedIntegralConstant(
                        V::<Any>::new_T::<Word>(WordBinopOp::right_Word(right_binop)),
                        &raw mut result.displacement,
                    ) {
                        // (S + (B + D))
                        result.base = WordBinopOp::left_Word(right_binop).base;
                    } else if (**(*this).selector).base.MatchSignedIntegralConstant(
                        V::<Any>::new_T::<Word>(WordBinopOp::left_Word(right_binop)),
                        &raw mut result.displacement,
                    ) {
                        // (S + (D + B))
                        result.base = WordBinopOp::right_Word(right_binop).base;
                    } else {
                        // Treat it as (S + B)
                        result.base = right;
                        result.displacement = 0;
                    }
                    return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                        &raw mut result,
                    );
                }
            }
            // Check (S + D)
            if (**(*this).selector)
                .base
                .MatchSignedIntegralConstant(V::<Any>::new_OpIndex(right), &raw mut result.displacement)
            {
                result.base = OpIndex::new();
                return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                    &raw mut result,
                );
            }
            // Treat it as (S + B)
            result.base = right;
            result.displacement = 0;
            return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                &raw mut result,
            );
        }
        __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_nullopt_t_7c9c5(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_435 {
    pub selector: *mut *mut InstructionSelector,
}

impl TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_435 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: OpIndex,
        right: OpIndex,
        left_add_left: OpIndex,
        left_add_right: OpIndex,
    ) -> __Cr_optional_15d95<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = kPositiveDisplacement;
        if MatchScaledIndex(
            *(*this).selector,
            left_add_left,
            &raw mut result.index,
            &raw mut result.scale,
            std::ptr::null_mut::<bool>(),
        ) {
            result.displacement_mode = kPositiveDisplacement;
            // Check ((S + D) + B)
            if (**(*this).selector)
                .base
                .MatchSignedIntegralConstant(V::<Any>::new_OpIndex(left_add_right), &raw mut result.displacement)
            {
                result.base = right;
                return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                    &raw mut result,
                );
            }
            // Check ((S + B) + D)
            if (**(*this).selector)
                .base
                .MatchSignedIntegralConstant(V::<Any>::new_OpIndex(right), &raw mut result.displacement)
            {
                result.base = left_add_right;
                return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                    &raw mut result,
                );
            }
            // Treat it as (B + B) and use index as right B.
            result.base = left;
            result.index = right;
            result.scale = 0;
            return __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_T_389_566ab(
                &raw mut result,
            );
        }
        __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_nullopt_t_7c9c5(nullopt)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_470 {
    pub selector: *mut *mut InstructionSelector,
    pub match_S_plus_plus: *mut TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_435,
}

impl TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_470 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        left: OpIndex,
        right: OpIndex,
    ) -> __Cr_optional_15d95<BaseWithScaledIndexAndDisplacementMatch> {
        let mut result = BaseWithScaledIndexAndDisplacementMatch::new();
        result.displacement_mode = kPositiveDisplacement;
        // Check ((... + ...) + ...)
        let left_add = Operation::turboshaft_TryCast_const_1024_c504d::<
            WordBinopOp,
            { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
        >((**(*this).selector).base.Get(V_AnyOrNone::new_OpIndex(left)));
        if !left_add.is_null() && (*left_add).kind == word_binop_op_kind::kAdd {
            // Check ((S + ...) + ...)
            let mut maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_435::call(
                (*this).match_S_plus_plus,
                left,
                right,
                WordBinopOp::left_Word(left_add).base,
                WordBinopOp::right_Word(left_add).base,
            );
            if __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_to_bool_const_7821f(
                &raw const maybe_res,
            ) {
                return maybe_res;
            }
            // Check ((... + S) + ...)
            maybe_res = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop_Lambda_435::call(
                (*this).match_S_plus_plus,
                left,
                right,
                WordBinopOp::right_Word(left_add).base,
                WordBinopOp::left_Word(left_add).base,
            );
            if __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_to_bool_const_7821f(
                &raw const maybe_res,
            ) {
                return maybe_res;
            }
        }
        __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_new_nullopt_t_7c9c5(nullopt)
    }
}

pub unsafe fn TryMatchBaseWithScaledIndexAndDisplacement32(
    selector: *mut InstructionSelector,
    node: OpIndex,
) -> __Cr_optional_15d95<BaseWithScaledIndexAndDisplacementMatch> {
    TryMatchBaseWithScaledIndexAndDisplacement64(selector, node)
}

/// Adds X64-specific methods for generating operands.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct X64OperandGenerator {
    pub base: OperandGenerator,
}

impl X64OperandGenerator {
    #[inline]
    pub unsafe fn new(selector: *mut InstructionSelector) -> Self { Self { base: OperandGenerator::new(selector) } }

    #[inline]
    pub unsafe fn CanBeImmediate(this: *mut Self, node: OpIndex) -> bool {
        CanBeImmediate((*this).base.selector(), node)
    }

    #[inline]
    pub unsafe fn GetImmediateIntegerValue(this: *mut Self, node: OpIndex) -> i32 {
        GetImmediateIntegerValue((*this).base.selector(), node)
    }

    #[inline]
    pub unsafe fn CanBeMemoryOperand(
        this: *mut Self,
        opcode: u32,
        node: OpIndex,
        input: OpIndex,
        effect_level: i32,
    ) -> bool {
        if !InstructionSelector::IsLoadOrLoadImmutable((*this).base.selector(), input) {
            return false;
        }
        if !InstructionSelector::CanCover((*this).base.selector(), node, input) {
            return false;
        }
        if effect_level != InstructionSelector::GetEffectLevel((*this).base.selector(), input) {
            return false;
        }
        let rep =
            InstructionSelector_LoadView::loaded_rep(&InstructionSelector::load_view((*this).base.selector(), input))
                .representation();
        match opcode {
            kX64And | kX64Or | kX64Xor | kX64Add | kX64Add64_3 | kX64Add128 | kX64Sub128 | kX64Sub | kX64Push
            | kX64Cmp | kX64Test | kX64ImulWide | kX64UmulWide => {
                // When pointer compression is enabled 64-bit memory operands can't be
                // used for tagged values.
                return rep == machine_representation::kWord64;
            }
            kX64And32 | kX64Or32 | kX64Xor32 | kX64Add32 | kX64Sub32 | kX64Cmp32 | kX64Test32 => {
                // When pointer compression is enabled 32-bit memory operands can be
                // used for tagged values.
                return rep == machine_representation::kWord32 || (IsAnyTagged(rep) || IsAnyCompressed(rep));
            }
            kAVXFloat64Add | kAVXFloat64Sub | kAVXFloat64Mul => {
                // This is currently always true; it's a condition for symmetry with
                // the Float32 case.
                return rep == machine_representation::kFloat64;
            }
            kAVXFloat32Add | kAVXFloat32Sub | kAVXFloat32Mul => {
                // Representation can be different for f16-to-f32 promoting loads.
                return rep == machine_representation::kFloat32;
            }
            kX64Cmp16 | kX64Test16 => return rep == machine_representation::kWord16,
            kX64Cmp8 | kX64Test8 => return rep == machine_representation::kWord8,
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn IsZeroIntConstant(self, node: OpIndex) -> bool {
        let op = (*self.base.selector())
            .base
            .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_OpIndex(node));
        if !op.is_null() {
            match (*op).kind {
                constant_op_kind::kWord32 => return ConstantOp::word32(op) == 0,
                constant_op_kind::kWord64 => return ConstantOp::word64(op) == 0,
                _ => {}
            }
        }
        false
    }

    #[inline]
    pub unsafe fn GenerateMemoryOperandInputs(
        this: *mut Self,
        index: OptionalOpIndex,
        scale_exponent: i32,
        mut base: OpIndex,
        mut displacement: isize,
        displacement_mode: DisplacementMode,
        inputs: *mut InstructionOperand,
        input_count: *mut usize,
        reg_kind: OperandGenerator_RegisterUseKind,
    ) -> AddressingMode {
        let base_before_folding = base;
        let mut fold_base_into_displacement = false;
        let mut fold_value: isize = 0;
        if base.valid() && (index.base.valid() || displacement != 0) {
            if Self::CanBeImmediate(this, base) && index.base.valid() && ValueFitsIntoImmediate(displacement) {
                fold_value = Self::GetImmediateIntegerValue(this, base) as isize;
                if displacement_mode == kNegativeDisplacement {
                    fold_value = fold_value.wrapping_sub(displacement);
                } else {
                    fold_value = fold_value.wrapping_add(displacement);
                }
                if fold_value == 0 {
                    base = OpIndex::new();
                    displacement = 0;
                } else if ValueFitsIntoImmediate(fold_value) {
                    base = OpIndex::new();
                    fold_base_into_displacement = true;
                }
            } else if (*this).IsZeroIntConstant(base) {
                base = OpIndex::new();
            }
        }
        let mode: AddressingMode;
        if base.valid() {
            *inputs.add({
                let v_1 = *input_count;
                *input_count = v_1.wrapping_add(1);
                v_1
            }) = OperandGenerator::UseRegister_RegisterUseKind(this as *mut OperandGenerator, base, reg_kind);
            if index.base.valid() {
                *inputs.add({
                    let v_2 = *input_count;
                    *input_count = v_2.wrapping_add(1);
                    v_2
                }) = OperandGenerator::UseRegister_RegisterUseKind(
                    this as *mut OperandGenerator,
                    index.value(),
                    reg_kind,
                );
                if displacement != 0 {
                    *inputs.add({
                        let v_3 = *input_count;
                        *input_count = v_3.wrapping_add(1);
                        v_3
                    }) = OperandGenerator::UseImmediate64(
                        this as *mut OperandGenerator,
                        if displacement_mode == kNegativeDisplacement {
                            displacement.wrapping_neg()
                        } else {
                            displacement
                        },
                    );
                    mode = *(X64OperandGenerator_GenerateMemoryOperandInputs_kMRnI_modes.p() as *const AddressingMode)
                        .offset(scale_exponent as isize);
                } else {
                    mode = *(X64OperandGenerator_GenerateMemoryOperandInputs_kMRn_modes.p() as *const AddressingMode)
                        .offset(scale_exponent as isize);
                }
            } else if displacement == 0 {
                mode = kMode_MR;
            } else {
                *inputs.add({
                    let v_4 = *input_count;
                    *input_count = v_4.wrapping_add(1);
                    v_4
                }) = OperandGenerator::UseImmediate64(
                    this as *mut OperandGenerator,
                    if displacement_mode == kNegativeDisplacement { displacement.wrapping_neg() } else { displacement },
                );
                mode = kMode_MRI;
            }
        } else if fold_base_into_displacement {
            *inputs.add({
                let v_5 = *input_count;
                *input_count = v_5.wrapping_add(1);
                v_5
            }) = OperandGenerator::UseRegister_RegisterUseKind(this as *mut OperandGenerator, index.value(), reg_kind);
            *inputs.add({
                let v_6 = *input_count;
                *input_count = v_6.wrapping_add(1);
                v_6
            }) = OperandGenerator::UseImmediate(this as *mut OperandGenerator, fold_value as i32);
            mode = *(X64OperandGenerator_GenerateMemoryOperandInputs_kMnI_modes_693.p() as *const AddressingMode)
                .offset(scale_exponent as isize);
        } else if displacement != 0 {
            if !index.base.valid() {
                // This seems to only occur in (0 + k) cases, but we don't have an
                // addressing mode for a simple constant, so we use the base in a
                // register for kMode_MRI.
                rt::check!(
                    (*this).IsZeroIntConstant(base_before_folding),
                    V8_Fatal,
                    c"IsZeroIntConstant(base_before_folding)"
                );
                *inputs.add({
                    let v_7 = *input_count;
                    *input_count = v_7.wrapping_add(1);
                    v_7
                }) = OperandGenerator::UseRegister_RegisterUseKind(
                    this as *mut OperandGenerator,
                    base_before_folding,
                    reg_kind,
                );
                *inputs.add({
                    let v_8 = *input_count;
                    *input_count = v_8.wrapping_add(1);
                    v_8
                }) = OperandGenerator::UseImmediate64(
                    this as *mut OperandGenerator,
                    if displacement_mode == kNegativeDisplacement { displacement.wrapping_neg() } else { displacement },
                );
                mode = kMode_MRI;
            } else {
                *inputs.add({
                    let v_9 = *input_count;
                    *input_count = v_9.wrapping_add(1);
                    v_9
                }) = OperandGenerator::UseRegister_RegisterUseKind(
                    this as *mut OperandGenerator,
                    index.value(),
                    reg_kind,
                );
                *inputs.add({
                    let v_10 = *input_count;
                    *input_count = v_10.wrapping_add(1);
                    v_10
                }) = OperandGenerator::UseImmediate64(
                    this as *mut OperandGenerator,
                    if displacement_mode == kNegativeDisplacement { displacement.wrapping_neg() } else { displacement },
                );
                mode = *(X64OperandGenerator_GenerateMemoryOperandInputs_kMnI_modes_712.p() as *const AddressingMode)
                    .offset(scale_exponent as isize);
            }
        } else {
            *inputs.add({
                let v_11 = *input_count;
                *input_count = v_11.wrapping_add(1);
                v_11
            }) = OperandGenerator::UseRegister_RegisterUseKind(this as *mut OperandGenerator, index.value(), reg_kind);
            mode = *(X64OperandGenerator_GenerateMemoryOperandInputs_kMn_modes.p() as *const AddressingMode)
                .offset(scale_exponent as isize);
            if mode == kMode_MR1 {
                // [%r1 + %r1*1] has a smaller encoding than [%r1*2+0]
                *inputs.add({
                    let v_12 = *input_count;
                    *input_count = v_12.wrapping_add(1);
                    v_12
                }) = OperandGenerator::UseRegister_RegisterUseKind(
                    this as *mut OperandGenerator,
                    index.value(),
                    reg_kind,
                );
            }
        }
        mode
    }
}

pub static X64OperandGenerator_GenerateMemoryOperandInputs_kMRnI_modes: rt::Const<[AddressingMode; 4]> =
    rt::Const::new([kMode_MR1I, kMode_MR2I, kMode_MR4I, kMode_MR8I]);

pub static X64OperandGenerator_GenerateMemoryOperandInputs_kMRn_modes: rt::Const<[AddressingMode; 4]> =
    rt::Const::new([kMode_MR1, kMode_MR2, kMode_MR4, kMode_MR8]);

pub static X64OperandGenerator_GenerateMemoryOperandInputs_kMnI_modes_693: rt::Const<[AddressingMode; 4]> =
    rt::Const::new([kMode_MRI, kMode_M2I, kMode_M4I, kMode_M8I]);

pub static X64OperandGenerator_GenerateMemoryOperandInputs_kMnI_modes_712: rt::Const<[AddressingMode; 4]> =
    rt::Const::new([kMode_MRI, kMode_M2I, kMode_M4I, kMode_M8I]);

pub static X64OperandGenerator_GenerateMemoryOperandInputs_kMn_modes: rt::Const<[AddressingMode; 4]> =
    rt::Const::new([kMode_MR, kMode_MR1, kMode_M4, kMode_M8]);

impl X64OperandGenerator {
    #[inline]
    pub unsafe fn GetEffectiveIndexOperand(
        this: *mut Self,
        index: OpIndex,
        mode: *mut AddressingMode,
    ) -> InstructionOperand {
        if Self::CanBeImmediate(this, index) {
            *mode = kMode_MRI;
            OperandGenerator::UseImmediate_OpIndex(this as *mut OperandGenerator, index)
        } else {
            *mode = kMode_MR1;
            OperandGenerator::UseUniqueRegister(this as *mut OperandGenerator, index)
        }
    }

    #[inline]
    pub unsafe fn CanBeBetterLeftOperand(self, node: OpIndex) -> bool {
        !InstructionSelector::IsReallyLive(self.base.selector(), node)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadStoreView {
    pub base: OpIndex,
    pub index: OptionalOpIndex,
    pub offset: i32,
}

impl LoadStoreView {
    #[inline]
    pub unsafe fn new(op: *const Operation) -> Self {
        let mut this = Self { base: OpIndex::new(), index: OptionalOpIndex::new(), offset: 0 };
        let load = Operation::turboshaft_TryCast_const_1024_c504d::<
            LoadOp,
            { OperationT::<LoadOp>::turboshaft_opcode_52898 },
        >(op);
        if !load.is_null() {
            this.base = LoadOp::base(load);
            this.index = LoadOp::index(load);
            this.offset = (*load).offset;
        } else {
            let store = Operation::Cast_const::<StoreOp>(op);
            this.base = StoreOp::base(store);
            this.index = StoreOp::index(store);
            this.offset = (*store).offset;
        }
        this
    }
}

impl X64OperandGenerator {
    pub unsafe fn GetEffectiveAddressMemoryOperand(
        this: *mut Self,
        operand: OpIndex,
        inputs: *mut InstructionOperand,
        input_count: *mut usize,
        reg_kind: OperandGenerator_RegisterUseKind,
    ) -> AddressingMode {
        let op = (*this).base.base.Get(V_AnyOrNone::new_OpIndex(operand));
        if Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>(op)
            || Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<StoreOp>::turboshaft_opcode_41cbd }>(op)
        {
            let load_or_store = LoadStoreView::new(op);
            let mut reference = ExternalReference::new();
            if (*this).base.base.MatchExternalConstant(V::<Any>::new_OpIndex(load_or_store.base), &raw mut reference)
                && !load_or_store.index.base.valid()
            {
                if InstructionSelector::CanAddressRelativeToRootsRegister((*this).base.selector(), &raw const reference)
                {
                    let delta = (load_or_store.offset as isize).wrapping_add(
                        MacroAssemblerBase::RootRegisterOffsetForExternalReference(
                            InstructionSelector::isolate((*this).base.selector()),
                            &raw const reference,
                        ),
                    );
                    if is_int32(delta) {
                        *inputs.add({
                            let v_1 = *input_count;
                            *input_count = v_1.wrapping_add(1);
                            v_1
                        }) = OperandGenerator::TempImmediate(this as *mut OperandGenerator, delta as i32);
                        return kMode_Root;
                    }
                }
            }
        }
        let mut m = TryMatchBaseWithScaledIndexAndDisplacement64((*this).base.selector(), operand);
        if IsCompressed(
            (*this).base.selector(),
            (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m)).base,
        ) {
            let mut mode = kMode_MCR;
            *inputs.add({
                let v_2 = *input_count;
                *input_count = v_2.wrapping_add(1);
                v_2
            }) = OperandGenerator::UseRegister_RegisterUseKind(
                this as *mut OperandGenerator,
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m)).base,
                reg_kind,
            );
            if (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                .displacement
                != 0
            {
                *inputs.add({
                    let v_3 = *input_count;
                    *input_count = v_3.wrapping_add(1);
                    v_3
                }) = if (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                    &raw mut m,
                ))
                .displacement_mode
                    == kNegativeDisplacement
                {
                    OperandGenerator::UseImmediate(
                        this as *mut OperandGenerator,
                        (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                            &raw mut m,
                        ))
                        .displacement
                        .wrapping_neg() as i32,
                    )
                } else {
                    OperandGenerator::UseImmediate(
                        this as *mut OperandGenerator,
                        (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                            &raw mut m,
                        ))
                        .displacement as i32,
                    )
                };
                mode = kMode_MCRI;
            }
            return mode;
        }
        if (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
            .base
            .valid()
            && Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadRootRegisterOp>::turboshaft_opcode_35b16 }>(
                (*(*this).base.selector()).base.Get(V_AnyOrNone::new_OpIndex(
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .base,
                )),
            )
            && !(*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                .index
                .valid()
        {
            *inputs.add({
                let v_4 = *input_count;
                *input_count = v_4.wrapping_add(1);
                v_4
            }) = OperandGenerator::UseImmediate(
                this as *mut OperandGenerator,
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                    .displacement as i32,
            );
            kMode_Root
        } else if ValueFitsIntoImmediate(
            (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                .displacement,
        ) {
            Self::GenerateMemoryOperandInputs(
                this,
                OptionalOpIndex::new_OpIndex(
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .index,
                ),
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                    .scale,
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m)).base,
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                    .displacement,
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                    .displacement_mode,
                inputs,
                input_count,
                reg_kind,
            )
        } else if !(*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
            .base
            .valid()
            && (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                .displacement_mode
                == kPositiveDisplacement
        {
            // The displacement cannot be an immediate, but we can use the
            // displacement as base instead and still benefit from addressing
            // modes for the scale.
            FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
        } else {
            // TODO(nicohartmann@): Turn this into a `DCHECK` once we have some
            // coverage.
            let _cmp = CmpEQImpl_isize_i32(
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                    .displacement,
                0,
            );
            rt::check!(_cmp, V8_Fatal, c"m->displacement == 0");
            *inputs.add({
                let v_5 = *input_count;
                *input_count = v_5.wrapping_add(1);
                v_5
            }) = OperandGenerator::UseRegister_RegisterUseKind(
                this as *mut OperandGenerator,
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m)).base,
                reg_kind,
            );
            *inputs.add({
                let v_6 = *input_count;
                *input_count = v_6.wrapping_add(1);
                v_6
            }) = OperandGenerator::UseRegister_RegisterUseKind(
                this as *mut OperandGenerator,
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                    .index,
                reg_kind,
            );
            kMode_MR1
        }
    }
}

pub unsafe fn GetLoadOpcode_MemoryRepresentation(
    loaded_rep: MemoryRepresentation,
    result_rep: RegisterRepresentation,
) -> ArchOpcode {
    // NOTE: The meaning of `loaded_rep` = `MemoryRepresentation::AnyTagged()` is
    // we are loading a compressed tagged field, while `result_rep` =
    // `RegisterRepresentation::Tagged()` refers to an uncompressed tagged value.
    match loaded_rep.to_Enum() {
        0 => return kX64Movsxbl,
        1 => return kX64Movzxbl,
        2 => return kX64Movsxwl,
        3 => return kX64Movzxwl,
        4 | 5 => return kX64Movl,
        6 | 7 => return kX64Movq,
        8 => return kX64Movsh,
        9 => return kX64Movss,
        10 => return kX64Movsd,
        11 | 12 => {
            if op_eq_MaybeRegisterRepresentation(result_rep.base, RegisterRepresentation::Compressed().base) {
                return kX64Movl;
            }
            return kX64MovqDecompressTagged;
        }
        13 => {
            if op_eq_MaybeRegisterRepresentation(result_rep.base, RegisterRepresentation::Compressed().base) {
                return kX64Movl;
            }
            return kX64MovqDecompressTaggedSigned;
        }
        14 | 15 | 16 => return kX64Movq,
        17 => return kX64MovqDecompressProtected,
        18 => {
            // Only LoadTrustedPointer uses this representation.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        19 => return kX64MovqDecodeSandboxedPointer,
        20 => return kX64Movdqu,
        21 => return kX64Movdqu256,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn GetLoadOpcode(load_rep: MachineType) -> ArchOpcode {
    let mut opcode: ArchOpcode = 0;
    match load_rep.representation() {
        machine_representation::kFloat16 => {
            opcode = kX64Movsh;
        }
        machine_representation::kFloat32 => {
            opcode = kX64Movss;
        }
        machine_representation::kFloat64 => {
            opcode = kX64Movsd;
        }
        // Fall through.
        machine_representation::kBit | machine_representation::kWord8 => {
            opcode = if load_rep.IsSigned() { kX64Movsxbl } else { kX64Movzxbl };
        }
        machine_representation::kWord16 => {
            opcode = if load_rep.IsSigned() { kX64Movsxwl } else { kX64Movzxwl };
        }
        machine_representation::kWord32 => {
            opcode = kX64Movl;
        }
        // Fall through.
        machine_representation::kCompressedPointer | machine_representation::kCompressed => {
            opcode = kX64Movl;
        }
        machine_representation::kTaggedSigned => {
            opcode = kX64MovqDecompressTaggedSigned;
        }
        machine_representation::kTaggedPointer | machine_representation::kTagged => {
            opcode = kX64MovqDecompressTagged;
        }
        machine_representation::kWord64 => {
            opcode = kX64Movq;
        }
        machine_representation::kProtectedPointer => {
            opcode = kX64MovqDecompressProtected;
        }
        machine_representation::kSandboxedPointer => {
            opcode = kX64MovqDecodeSandboxedPointer;
        }
        machine_representation::kSimd128 => {
            opcode = kX64Movdqu;
        }
        // Fall through.
        machine_representation::kSimd256 => {
            opcode = kX64Movdqu256;
        }
        // Fall through.
        // Fall through.
        // Fall through.
        machine_representation::kNone
        | machine_representation::kMapWord
        | machine_representation::kTrustedPointer
        | machine_representation::kFloat16RawBits => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    opcode
}

pub unsafe fn GetStoreOpcode(stored_rep: MemoryRepresentation) -> ArchOpcode {
    match stored_rep.to_Enum() {
        0 | 1 => return kX64Movb,
        2 | 3 => return kX64Movw,
        4 | 5 => return kX64Movl,
        6 | 7 => return kX64Movq,
        8 => return kX64Movsh,
        9 => return kX64Movss,
        10 => return kX64Movsd,
        11 | 12 | 13 => return kX64MovqCompressTagged,
        14 | 15 | 16 => return kX64Movq,
        17 => {
            // We never store directly to protected pointers from generated code.
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        18 => return kX64MovqStoreTrustedPointer,
        19 => return kX64MovqEncodeSandboxedPointer,
        20 => return kX64Movdqu,
        21 => return kX64Movdqu256,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn GetSeqCstStoreOpcode(store_rep: StoreRepresentation) -> ArchOpcode {
    match store_rep.representation() {
        machine_representation::kWord8 => kAtomicStoreWord8,
        machine_representation::kWord16 => kAtomicStoreWord16,
        machine_representation::kWord32 => kAtomicStoreWord32,
        machine_representation::kWord64 => kX64Word64AtomicStoreWord64,
        // Fall through.
        // Fall through.
        machine_representation::kTaggedSigned
        | machine_representation::kTaggedPointer
        | machine_representation::kTagged => kAtomicStoreWord32,
        // Fall through.
        machine_representation::kCompressedPointer | machine_representation::kCompressed => kAtomicStoreWord32,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

/// Used for pmin/pmax and relaxed min/max.
pub unsafe fn VisitMinOrMax<const VEC_LEN: u8>(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    flip_inputs: bool,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    let dst: InstructionOperand = if InstructionSelector::IsSupported(selector, AVX) {
        OperandGenerator::DefineAsRegister(&raw mut g.base, node)
    } else {
        OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
    };
    let instr_code = opcode | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(VEC_LEN);
    if flip_inputs {
        // Due to the way minps/minpd work, we want the dst to be same as the second
        // input: b = pmin(a, b) directly maps to minps b a.
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            instr_code,
            dst,
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            instr_code,
            dst,
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

impl InstructionSelector {
    pub unsafe fn VisitTraceInstruction(this: *mut Self, node: OpIndex) {
        // Currently not used by Turboshaft.
        FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!())
    }

    pub unsafe fn VisitStackSlot(this: *mut Self, node: OpIndex) {
        let stack_slot = (*this).base.Cast::<StackSlotOp>(V_AnyOrNone::new_OpIndex(node));
        let slot = Frame::AllocateSpillSlot(
            (*this).frame_,
            (*stack_slot).size,
            (*stack_slot).alignment,
            (*stack_slot).is_tagged,
        );
        let mut g = OperandGenerator::new(this);
        {
            let mut t_1 = rt::room!(Constant);
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kArchStackSlot,
                OperandGenerator::DefineAsRegister(&raw mut g, node),
                InstructionSequence::AddImmediate(Self::sequence(this), {
                    Constant::ctor(&raw mut t_1, slot);
                    &raw mut t_1
                })
                .base,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitAbortCSADcheck(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let check = (*this).base.Cast::<AbortCSADcheckOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kArchAbortCSADcheck,
            OperandGenerator::NoOutput(&raw mut g.base),
            OperandGenerator::UseFixed(&raw mut g.base, AbortCSADcheckOp::message(check).base, rdx),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitLoadLane(this: *mut Self, node: OpIndex) {
        let load = Operation::Cast_const::<Simd128LaneMemoryOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut opcode = kArchNop;
        match (*load).lane_kind {
            simd128_lane_memory_op_lane_kind::k8 => {
                opcode = kX64Pinsrb;
            }
            simd128_lane_memory_op_lane_kind::k16 => {
                opcode = kX64Pinsrw;
            }
            simd128_lane_memory_op_lane_kind::k32 => {
                opcode = kX64Pinsrd;
            }
            simd128_lane_memory_op_lane_kind::k64 => {
                opcode = kX64Pinsrq;
            }
            _ => {}
        }
        let mut g = X64OperandGenerator::new(this);
        let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineAsRegister(&raw mut g.base, node)];
        // Input 0 is value node, 1 is lane idx, and GetEffectiveAddressMemoryOperand
        // uses up to 3 inputs. This ordering is consistent with other operations that
        // use the same opcode.
        rt::local!(inputs, [InstructionOperand; 5]);
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
        let mut input_count: usize = 0;
        *(inputs as *mut InstructionOperand).add({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        }) = OperandGenerator::UseRegister(&raw mut g.base, Simd128LaneMemoryOp::value(load));
        *(inputs as *mut InstructionOperand).add({
            let v_3 = input_count;
            input_count = v_3.wrapping_add(1);
            v_3
        }) = OperandGenerator::UseImmediate(&raw mut g.base, (*load).lane as i32);
        let mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
            &raw mut g,
            node,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            operand_generator_register_use_kind::kUseRegister,
        );
        opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(mode);
        // x64 supports unaligned loads.
        if (*load).kind.with_trap_handler() {
            opcode |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            1,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitLoadTransform(this: *mut Self, node: OpIndex) {
        let op = Operation::Cast_const::<Simd128LoadTransformOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut opcode: ArchOpcode = 0;
        match (*op).transform_kind {
            simd128_load_transform_op_transform_kind::k8x8S => {
                opcode = kX64S128Load8x8S;
            }
            simd128_load_transform_op_transform_kind::k8x8U => {
                opcode = kX64S128Load8x8U;
            }
            simd128_load_transform_op_transform_kind::k16x4S => {
                opcode = kX64S128Load16x4S;
            }
            simd128_load_transform_op_transform_kind::k16x4U => {
                opcode = kX64S128Load16x4U;
            }
            simd128_load_transform_op_transform_kind::k32x2S => {
                opcode = kX64S128Load32x2S;
            }
            simd128_load_transform_op_transform_kind::k32x2U => {
                opcode = kX64S128Load32x2U;
            }
            simd128_load_transform_op_transform_kind::k8Splat => {
                opcode = kX64S128Load8Splat;
            }
            simd128_load_transform_op_transform_kind::k16Splat => {
                opcode = kX64S128Load16Splat;
            }
            simd128_load_transform_op_transform_kind::k32Splat => {
                opcode = kX64S128Load32Splat;
            }
            simd128_load_transform_op_transform_kind::k64Splat => {
                opcode = kX64S128Load64Splat;
            }
            simd128_load_transform_op_transform_kind::k32Zero => {
                opcode = kX64Movss;
            }
            simd128_load_transform_op_transform_kind::k64Zero => {
                opcode = kX64Movsd;
            }
            _ => {}
        }
        // x64 supports unaligned loads
        let mut code = opcode;
        if (*op).load_kind.with_trap_handler() {
            code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
        }
        Self::VisitLoad_OpIndex(this, node, node, code);
    }

    pub unsafe fn VisitS256Const(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        rt::local!(val, [u32; InstructionSelector_VisitS256Const_kUint32Immediates as usize]);
        let constant = (*this).base.Cast::<Simd256ConstantOp>(V_AnyOrNone::new_OpIndex(node));
        rt::memcpy_inline(
            val as *mut rt::c_void,
            __Cr_array_b7f31::<u8, 32>::data_const(&raw const (*constant).value) as *const rt::c_void,
            kSimd256Size as usize,
        );
        // If all bytes are zeros or ones, avoid emitting code for generic constants
        let all_zeros = __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_c654e(
            __Cr_begin_T_23_a9371::<u32, 8>(val),
            __Cr_end_T_28_6c3bd::<u32, 8>(val),
            InstructionSelector_VisitS256Const_Lambda_1226 { _empty: 0 },
        );
        // It's should not happen for Turboshaft, IsZero is checked earlier in
        // instruction selector
        let all_ones = __Cr_all_of_u32_ptr_Lambda_u32_ptr_u32_ptr_Lambda_39_e43a5(
            __Cr_begin_T_23_a9371::<u32, 8>(val),
            __Cr_end_T_28_6c3bd::<u32, 8>(val),
            InstructionSelector_VisitS256Const_Lambda_1231 { _empty: 0 },
        );
        let dst = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        if all_zeros {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if all_ones {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SAllOnes | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_fbc04(
                this,
                kX64S256Const,
                dst,
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[0] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[1] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[2] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[3] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[4] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[5] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[6] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, (*val)[7] as i32),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }
}

pub const InstructionSelector_VisitS256Const_kUint32Immediates: i32 = (kSimd256Size as usize / size_of::<u32>()) as i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_VisitS256Const_Lambda_1226 {
    pub _empty: u8,
}

impl InstructionSelector_VisitS256Const_Lambda_1226 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: u32) -> bool { v == 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSelector_VisitS256Const_Lambda_1231 {
    pub _empty: u8,
}

impl InstructionSelector_VisitS256Const_Lambda_1231 {
    #[inline]
    pub unsafe fn call(this: *const Self, v: u32) -> bool { v == u32::MAX }
}

impl InstructionSelector {
    pub unsafe fn VisitS256Zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitSimd256LoadTransform(this: *mut Self, node: OpIndex) {
        let op = Operation::Cast_const::<Simd256LoadTransformOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut opcode: ArchOpcode = 0;
        match (*op).transform_kind {
            simd256_load_transform_op_transform_kind::k8x16S => {
                opcode = kX64S256Load8x16S;
            }
            simd256_load_transform_op_transform_kind::k8x16U => {
                opcode = kX64S256Load8x16U;
            }
            simd256_load_transform_op_transform_kind::k8x8U => {
                opcode = kX64S256Load8x8U;
            }
            simd256_load_transform_op_transform_kind::k16x8S => {
                opcode = kX64S256Load16x8S;
            }
            simd256_load_transform_op_transform_kind::k16x8U => {
                opcode = kX64S256Load16x8U;
            }
            simd256_load_transform_op_transform_kind::k32x4S => {
                opcode = kX64S256Load32x4S;
            }
            simd256_load_transform_op_transform_kind::k32x4U => {
                opcode = kX64S256Load32x4U;
            }
            simd256_load_transform_op_transform_kind::k8Splat => {
                opcode = kX64S256Load8Splat;
            }
            simd256_load_transform_op_transform_kind::k16Splat => {
                opcode = kX64S256Load16Splat;
            }
            simd256_load_transform_op_transform_kind::k32Splat => {
                opcode = kX64S256Load32Splat;
            }
            simd256_load_transform_op_transform_kind::k64Splat => {
                opcode = kX64S256Load64Splat;
            }
            _ => {}
        }
        // x64 supports unaligned loads
        let mut code = opcode;
        if (*op).load_kind.with_trap_handler() {
            code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
        }
        Self::VisitLoad_OpIndex(this, node, node, code);
    }

    pub unsafe fn VisitF32x8RelaxedMin(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64Minps, false);
    }

    pub unsafe fn VisitF32x8RelaxedMax(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64Maxps, false);
    }

    pub unsafe fn VisitF64x4RelaxedMin(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64Minpd, false);
    }

    pub unsafe fn VisitF64x4RelaxedMax(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64Maxpd, false);
    }

    pub unsafe fn VisitSimd256Shufd(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let shufd = Operation::Cast_const::<Simd256ShufdOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut dst = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        let src = OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256ShufdOp::input(shufd).base);
        let imm = OperandGenerator::UseImmediate(&raw mut g.base, (*shufd).control as i32);
        let mut inputs: [InstructionOperand; 2] = [src, imm];
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kX64Vpshufd,
            1,
            &raw mut dst,
            2,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitSimd256Shufps(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let shufps = Operation::Cast_const::<Simd256ShufpsOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut dst = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        let src1 = OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256ShufpsOp::left(shufps).base);
        let src2 = OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256ShufpsOp::right(shufps).base);
        let imm = OperandGenerator::UseImmediate(&raw mut g.base, (*shufps).control as i32);
        let mut inputs: [InstructionOperand; 3] = [src1, src2, imm];
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kX64Shufps,
            1,
            &raw mut dst,
            3,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitSimd256Unpack(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let unpack = Operation::Cast_const::<Simd256UnpackOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut dst = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        let src1 = OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256UnpackOp::left(unpack).base);
        let src2 = OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256UnpackOp::right(unpack).base);
        let mut inputs: [InstructionOperand; 2] = [src1, src2];
        let code: ArchOpcode = match (*unpack).kind {
            simd256_unpack_op_kind::k32x8High => kX64S32x8UnpackHigh,
            simd256_unpack_op_kind::k32x8Low => kX64S32x8UnpackLow,
            _ => FatalNoSecurityImpact(*kUnimplementedCodeMessage.p(), rt::va!()),
        };
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            code,
            1,
            &raw mut dst,
            2,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitSimdPack128To256(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = Operation::Cast_const::<SimdPack128To256Op>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let input0 =
            OperationT::<SimdPack128To256Op>::turboshaft_input_usize_const_07595(&raw const (*op).base.base, 0).base;
        let input1 =
            OperationT::<SimdPack128To256Op>::turboshaft_input_usize_const_07595(&raw const (*op).base.base, 1).base;
        let kHighLaneIndex: i32 = 1;
        let mut dst = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        let src0 = OperandGenerator::UseUniqueRegister(&raw mut g.base, input0);
        let src1 = OperandGenerator::UseUniqueRegister(&raw mut g.base, input1);
        let imm = OperandGenerator::UseImmediate(&raw mut g.base, kHighLaneIndex);
        let mut inputs: [InstructionOperand; 3] = [src0, src1, imm];
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kX64InsertI128,
            1,
            &raw mut dst,
            3,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    /// Visit the load node with a value and opcode to replace with.
    pub unsafe fn VisitLoad_OpIndex(this: *mut Self, node: OpIndex, value: OpIndex, opcode: u32) {
        let mut g = X64OperandGenerator::new(this);
        let temps: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
        let temp_count: usize = 0;
        let reg_kind = operand_generator_register_use_kind::kUseRegister;
        let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineAsRegister(&raw mut g.base, node)];
        let mut inputs = rt::room!([InstructionOperand; 3]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
            &raw mut g,
            value,
            &raw mut inputs as *mut InstructionOperand,
            &raw mut input_count,
            reg_kind,
        );
        let mut code = opcode | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(mode);
        if Self::is_load(this, node) {
            let load = Self::load_view(this, node);
            if InstructionSelector_LoadView::is_trapping(&raw const load) {
                code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
            }
            if InstructionSelector_LoadView::has_shared_base(&raw const load) {
                code |= BitField_SharedFlag_29_1::base_encode_T_c450b::<{ base_kShift_445f6 }>(StrongAlias::<
                    SharedFlagTag,
                    bool,
                >::base_new_T_68e01(
                    true
                ));
            }
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            code,
            1,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        );
    }

    pub unsafe fn VisitLoad(this: *mut Self, node: OpIndex) {
        let view = Self::load_view(this, node);
        Self::VisitLoad_OpIndex(
            this,
            node,
            node,
            GetLoadOpcode_MemoryRepresentation(
                InstructionSelector_LoadView::ts_loaded_rep(&raw const view),
                InstructionSelector_LoadView::ts_result_rep(&raw const view),
            ),
        );
    }

    pub unsafe fn VisitTrappingLoad(this: *mut Self, node: OpIndex) { Self::VisitLoad(this, node); }
}

/// Shared routine for Word32/Word64 Atomic Exchange
pub unsafe fn VisitAtomicExchange(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
    let mut g = X64OperandGenerator::new(selector);
    let mut addressing_mode: AddressingMode = 0;
    let mut inputs: [InstructionOperand; 3] = [
        OperandGenerator::UseUniqueRegister(&raw mut g.base, AtomicRMWOp::value(atomic_op)),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, AtomicRMWOp::base(atomic_op).base),
        X64OperandGenerator::GetEffectiveIndexOperand(
            &raw mut g,
            AtomicRMWOp::index(atomic_op).base,
            &raw mut addressing_mode,
        ),
    ];
    rt::local!(temps, base_SmallVector_fb147<InstructionOperand, 3>);
    <base_SmallVector_fb147<InstructionOperand, 3>>::ctor::<{ base_kInlineSize_c63ae }>(temps);
    let _temps = rt::guard(temps);
    if opcode == kAtomicExchangeWithWriteBarrier {
        <base_SmallVector_fb147<InstructionOperand, 3>>::base_push_back_T_935c9(
            temps,
            OperandGenerator::TempRegister(&raw mut g.base),
        );
        <base_SmallVector_fb147<InstructionOperand, 3>>::base_push_back_T_935c9(
            temps,
            OperandGenerator::TempRegister(&raw mut g.base),
        );
        <base_SmallVector_fb147<InstructionOperand, 3>>::base_push_back_T_935c9(
            temps,
            OperandGenerator::TempRegister(&raw mut g.base),
        );
    }
    let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)];
    let mut code = opcode
        | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode)
        | AtomicWidthField::base_encode_T_645d9::<{ base_kShift_39a91 }>(width);
    if access_kind == memory_access_kind::kTrapping {
        code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
    }
    InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
        selector,
        code,
        rt::len(&raw const outputs),
        &raw mut outputs as *mut InstructionOperand,
        rt::len(&raw const inputs),
        &raw mut inputs as *mut InstructionOperand,
        <base_SmallVector_fb147<InstructionOperand, 3>>::size(temps),
        <base_SmallVector_fb147<InstructionOperand, 3>>::data(temps),
    );
}

pub unsafe fn VisitStoreCommon(selector: *mut InstructionSelector, store: *const InstructionSelector_StoreView) {
    let mut g = X64OperandGenerator::new(selector);
    let base = (*store).base();
    let index = (*store).index();
    let mut value = (*store).value();
    let displacement = (*store).displacement();
    let element_size_log2 = (*store).element_size_log2();
    let mut atomic_order = (*store).memory_order();
    let acs_kind = (*store).access_kind();
    let store_rep = (*store).stored_rep();
    let mut write_barrier_kind = store_rep.write_barrier_kind();
    let is_atomic = (*store).is_atomic();
    let is_seqcst = atomic_order.__Cr_to_bool_const_b2e93()
        && *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut atomic_order) == atomic_memory_order::kSeqCst;
    if FlagValues::enable_unconditional_write_barriers.to_bool()
        && CanBeTaggedOrCompressedPointer(store_rep.representation())
    {
        write_barrier_kind = kFullWriteBarrier;
    }
    let access_mode: MemoryAccessMode =
        if acs_kind == memory_access_kind::kTrapping { kMemoryAccessTrapping } else { kMemoryAccessDirect };
    if write_barrier_kind != kNoWriteBarrier && !FlagValues::disable_write_barriers.to_bool() {
        // Uncompressed stores should not happen if we need a write barrier.
        rt::check!(op_ne((*store).ts_stored_rep(), MemoryRepresentation::AnyUncompressedTagged()) && op_ne((*store).ts_stored_rep(), MemoryRepresentation::UncompressedTaggedPointer()) && op_ne((*store).ts_stored_rep(), MemoryRepresentation::UncompressedTaggedPointer()), V8_Fatal, c"(store.ts_stored_rep() != MemoryRepresentation::AnyUncompressedTagged()) && (store.ts_stored_rep() != MemoryRepresentation::UncompressedTaggedPointer()) && (store.ts_stored_rep() != MemoryRepresentation::UncompressedTaggedPointer())");
        rt::local!(inputs, [InstructionOperand; 5]);
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
        let mut input_count: usize = 0;
        let mut addressing_mode = X64OperandGenerator::GenerateMemoryOperandInputs(
            &raw mut g,
            index,
            element_size_log2 as i32,
            base,
            displacement as isize,
            kPositiveDisplacement,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            operand_generator_register_use_kind::kUseUniqueRegister,
        );
        *(inputs as *mut InstructionOperand).add({
            let v_2 = input_count;
            input_count = v_2.wrapping_add(1);
            v_2
        }) = OperandGenerator::UseUniqueRegister(&raw mut g.base, value);
        let mut temps: [InstructionOperand; 2] =
            [OperandGenerator::TempRegister(&raw mut g.base), OperandGenerator::TempRegister(&raw mut g.base)];
        let mut code: u32;
        if store_rep.representation() == machine_representation::kTrustedPointer {
            // In this case we need to add the TrustedPointerTag as additional input.
            code = if write_barrier_kind == kSkippedWriteBarrier {
                kArchStoreTrustedSkippedWriteBarrier
            } else {
                kArchStoreTrustedWithWriteBarrier
            };
            code |= RecordWriteModeField::base_encode_T_645d9::<{ base_kShift_ac8b2 }>(
                record_write_mode::kValueIsTrustedPointer,
            );
            let tag = (*store).trusted_pointer_tag();
            *(inputs as *mut InstructionOperand).add({
                let v_3 = input_count;
                input_count = v_3.wrapping_add(1);
                v_3
            }) = OperandGenerator::UseImmediate64(&raw mut g.base, tag as isize);
        } else if write_barrier_kind == kSkippedWriteBarrier {
            code = if is_atomic { kArchAtomicStoreSkippedWriteBarrier } else { kArchStoreSkippedWriteBarrier };
            code |= BitField_bool_29_1::base_encode_bool_2f93b::<{ base_kShift_445f6 }>(
                store_rep.representation() == machine_representation::kTaggedSigned,
            );
        } else {
            code = if is_atomic { kArchAtomicStoreWithWriteBarrier } else { kArchStoreWithWriteBarrier };
            let record_write_mode = WriteBarrierKindToRecordWriteMode(write_barrier_kind);
            code |= RecordWriteModeField::base_encode_T_645d9::<{ base_kShift_ac8b2 }>(record_write_mode);
        }
        code |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
        code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(access_mode);
        if atomic_order.base.base.base.base.base.__Cr_has_value_const_bef97() {
            code |= BitField_AtomicMemoryOrder_27_1::base_encode_T_32665::<{ base_kShift_5b854 }>(
                *__Cr_optional_15d95::<u8>::__Cr_op_deref_67575(&raw mut atomic_order),
            );
        }
        InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            selector,
            code,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            inputs as *mut InstructionOperand,
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    } else {
        let mut temps: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
        let temp_count: usize = 0;
        let reg_kind = operand_generator_register_use_kind::kUseRegister;
        // Release and non-atomic stores emit MOV and sequentially consistent stores
        // emit XCHG.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html

        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_4| {
            *e_4 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let opcode: ArchOpcode;
        let addressing_mode: AddressingMode;
        if is_seqcst {
            // SeqCst stores emit XCHG instead of MOV, so encode the inputs as we
            // would for XCHG. XCHG can't encode the value as an immediate.
            *(&raw mut inputs as *mut InstructionOperand).add({
                let v_5 = input_count;
                input_count = v_5.wrapping_add(1);
                v_5
            }) = OperandGenerator::UseUniqueRegister(&raw mut g.base, value);
            addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                (*store).to_OpIndex(),
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                operand_generator_register_use_kind::kUseUniqueRegister,
            );
            opcode = GetSeqCstStoreOpcode(store_rep);
        } else {
            if ElementSizeLog2Of(store_rep.representation()) < kSystemPointerSizeLog2 {
                let mut value64 = V::<WordWithBits<64>>::new();
                if OperationMatcher::MatchTruncateWord64ToWord32(
                    selector as *const OperationMatcher,
                    V::<Any>::new_OpIndex(value),
                    ValueMatch_Word64_1::new(&raw mut value64),
                ) {
                    value = value64.base;
                }
            }
            addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                (*store).to_OpIndex(),
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                reg_kind,
            );
            let value_operand: InstructionOperand = if X64OperandGenerator::CanBeImmediate(&raw mut g, value) {
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, value)
            } else {
                OperandGenerator::UseRegister_RegisterUseKind(&raw mut g.base, value, reg_kind)
            };
            let v_6 = input_count;
            input_count = v_6.wrapping_add(1);
            *(&raw mut inputs as *mut InstructionOperand).add(v_6) = value_operand;
            opcode = GetStoreOpcode((*store).ts_stored_rep());
        }
        let mut code = opcode
            | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode)
            | AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(access_mode);
        InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            selector,
            code,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            temps,
        );
    }
}

impl InstructionSelector {
    pub unsafe fn VisitStorePair(this: *mut Self, node: OpIndex) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitStore(this: *mut Self, node: OpIndex) { VisitStoreCommon(this, &Self::store_view(this, node)); }

    pub unsafe fn VisitTrappingStore(this: *mut Self, node: OpIndex) {
        VisitStoreCommon(this, &Self::store_view(this, node));
    }

    /// Architecture supports unaligned access, therefore VisitLoad is used instead
    pub unsafe fn VisitUnalignedLoad(this: *mut Self, node: OpIndex) { rt::fatal!(V8_Fatal, c"unreachable code") }

    /// Architecture supports unaligned access, therefore VisitStore is used instead
    pub unsafe fn VisitUnalignedStore(this: *mut Self, node: OpIndex) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitStoreLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let store = Operation::Cast_const::<Simd128LaneMemoryOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut opcode = kArchNop;
        match (*store).lane_kind {
            simd128_lane_memory_op_lane_kind::k8 => {
                opcode = kX64Pextrb;
            }
            simd128_lane_memory_op_lane_kind::k16 => {
                opcode = kX64Pextrw;
            }
            simd128_lane_memory_op_lane_kind::k32 => {
                opcode = kX64S128Store32Lane;
            }
            simd128_lane_memory_op_lane_kind::k64 => {
                opcode = kX64S128Store64Lane;
            }
            _ => {}
        }
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
            &raw mut g,
            node,
            &raw mut inputs as *mut InstructionOperand,
            &raw mut input_count,
            operand_generator_register_use_kind::kUseRegister,
        );
        opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
        if (*store).kind.with_trap_handler() {
            opcode |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
        }
        let value_operand = OperandGenerator::UseRegister(&raw mut g.base, Simd128LaneMemoryOp::value(store));
        let v_2 = input_count;
        input_count = v_2.wrapping_add(1);
        *(&raw mut inputs as *mut InstructionOperand).add(v_2) = value_operand;
        *(&raw mut inputs as *mut InstructionOperand).add({
            let v_3 = input_count;
            input_count = v_3.wrapping_add(1);
            v_3
        }) = OperandGenerator::UseImmediate(&raw mut g.base, (*store).lane as i32);
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

/// Shared routine for multiple binary operations.
pub unsafe fn VisitBinop_FlagsContinuation_ptr(
    selector: *mut InstructionSelector,
    node: OpIndex,
    mut opcode: u32,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let binop = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    let mut left = Operation::input(binop, 0);
    let mut right = Operation::input(binop, 1);
    if InstructionSelector::IsCommutative(selector, node) {
        if (*selector).base.turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_OpIndex(left))
            && !(*selector)
                .base
                .turboshaft_Is_V_AnyOrNone_const_95_d77a3::<{ opcode_ }>(V_AnyOrNone::new_OpIndex(right))
        {
            __Cr_swap_T_T_41_4e003::<OpIndex>(&raw mut left, &raw mut right);
        }
    }
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    // TODO(turbofan): match complex addressing modes.
    if left.op_eq(right) {
        // If both inputs refer to the same operand, enforce allocating a register
        // for both of them to ensure that we don't end up generating code like
        // this:
        //
        //   mov rax, [rbp-0x10]
        //   add rax, [rbp-0x10]
        //   jo label
        let input = OperandGenerator::UseRegister(&raw mut g.base, left);
        let v_3 = input_count;
        input_count = v_3.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v_3) = input;
        let v_4 = input_count;
        input_count = v_4.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v_4) = input;
    } else if X64OperandGenerator::CanBeImmediate(&raw mut g, right) {
        *(inputs as *mut InstructionOperand).add({
            let v_5 = input_count;
            input_count = v_5.wrapping_add(1);
            v_5
        }) = OperandGenerator::UseRegister(&raw mut g.base, left);
        *(inputs as *mut InstructionOperand).add({
            let v_6 = input_count;
            input_count = v_6.wrapping_add(1);
            v_6
        }) = OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right);
    } else {
        let effect_level = InstructionSelector::GetEffectLevel_FlagsContinuation_ptr(selector, node, cont);
        if InstructionSelector::IsCommutative(selector, node)
            && g.CanBeBetterLeftOperand(right)
            && (!g.CanBeBetterLeftOperand(left)
                || !X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, right, effect_level))
        {
            __Cr_swap_T_T_41_4e003::<OpIndex>(&raw mut left, &raw mut right);
        }
        if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, right, effect_level) {
            *(inputs as *mut InstructionOperand).add({
                let v_7 = input_count;
                input_count = v_7.wrapping_add(1);
                v_7
            }) = OperandGenerator::UseRegister(&raw mut g.base, left);
            let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                right,
                inputs as *mut InstructionOperand,
                &raw mut input_count,
                operand_generator_register_use_kind::kUseRegister,
            );
            opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v_8 = input_count;
                input_count = v_8.wrapping_add(1);
                v_8
            }) = OperandGenerator::UseRegister(&raw mut g.base, left);
            *(inputs as *mut InstructionOperand).add({
                let v_9 = input_count;
                input_count = v_9.wrapping_add(1);
                v_9
            }) = OperandGenerator::Use(&raw mut g.base, right);
        }
    }
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
        OperandGenerator::DefineSameAsFirst(&raw mut g.base, node);
    output_count = output_count.wrapping_add(1);
    InstructionSelector::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
        selector,
        opcode,
        output_count,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        inputs as *mut InstructionOperand,
        cont,
    );
}

/// Shared routine for multiple binary operations.
pub unsafe fn GetWord32Constant(
    selector: *mut InstructionSelector,
    node: OpIndex,
    allow_implicit_int64_truncation: bool,
) -> __Cr_optional_15d95<i32> {
    let constant = (*selector)
        .base
        .turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<ConstantOp, { opcode_ }>(V_AnyOrNone::new_OpIndex(node));
    if !constant.is_null() {
        if (*constant).kind == constant_op_kind::kWord32 {
            return __Cr_optional_15d95::<i32>::__Cr_new_u32_0_u32_ref_389_9bf4e(ConstantOp::word32(constant));
        }
        if allow_implicit_int64_truncation && (*constant).kind == constant_op_kind::kWord64 {
            return __Cr_optional_15d95::<i32>::__Cr_new_T_389_124fd(ConstantOp::word64(constant) as i32);
        }
    }
    __Cr_optional_15d95::<i32>::__Cr_new_nullopt_t_f52e7(nullopt)
}

pub unsafe fn VisitBinop(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    rt::local!(cont, FlagsContinuation);
    FlagsContinuation::ctor(cont);
    VisitBinop_FlagsContinuation_ptr(selector, node, opcode, cont);
}

impl InstructionSelector {
    pub unsafe fn VisitWord32And(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut left = V::<WordWithBits<32>>::new();
        if OperationMatcher::MatchWordBinop_Word32(
            this as *const OperationMatcher,
            V::<Any>::new_OpIndex(node),
            ValueMatch_Word32_1::new(&raw mut left),
            ValueMatch_Word32_1::new_u32(0xFF),
            OptionMatch::<u8>::new(),
            OptionMatch::<WordRepresentation>::new(),
        ) {
            if Self::is_load(this, left.base) {
                let load_rep = InstructionSelector_LoadView::loaded_rep(&Self::load_view(this, left.base));
                if load_rep.representation() == machine_representation::kWord8 && load_rep.IsUnsigned() {
                    Self::EmitIdentity(this, node);
                    return;
                }
            }
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64Movzxbl,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, left.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        } else if OperationMatcher::MatchWordBinop_Word32(
            this as *const OperationMatcher,
            V::<Any>::new_OpIndex(node),
            ValueMatch_Word32_1::new(&raw mut left),
            ValueMatch_Word32_1::new_u32(0xFFFF),
            OptionMatch::<u8>::new(),
            OptionMatch::<WordRepresentation>::new(),
        ) {
            if Self::is_load(this, left.base) {
                let load_rep = InstructionSelector_LoadView::loaded_rep(&Self::load_view(this, left.base));
                if (load_rep.representation() == machine_representation::kWord16
                    || load_rep.representation() == machine_representation::kWord8)
                    && load_rep.IsUnsigned()
                {
                    Self::EmitIdentity(this, node);
                    return;
                }
            }
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64Movzxwl,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, left.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        VisitBinop(this, node, kX64And32);
    }
}

pub unsafe fn TryGetRightWordConstant(selector: *mut InstructionSelector, node: OpIndex) -> __Cr_optional_15d95<usize> {
    let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
        WordBinopOp,
        { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
    >((*selector).base.Get(V_AnyOrNone::new_OpIndex(node)));
    if !binop.is_null() {
        let mut value: usize = 0;
        if (*selector)
            .base
            .MatchUnsignedIntegralConstant(V::<Any>::new_T::<Word>(WordBinopOp::right_Word(binop)), &raw mut value)
        {
            return __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(value);
        }
    }
    __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt)
}

impl InstructionSelector {
    pub unsafe fn VisitWord64And(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut constant = TryGetRightWordConstant(this, node);
        if constant.__Cr_to_bool_const_b2e93() {
            let left = Operation::input((*this).base.Get(V_AnyOrNone::new_OpIndex(node)), 0);
            if *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant) == 0xFF {
                Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                    this,
                    kX64Movzxbq,
                    OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                    OperandGenerator::Use(&raw mut g.base, left),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            } else if *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant) == 0xFFFF {
                Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                    this,
                    kX64Movzxwq,
                    OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                    OperandGenerator::Use(&raw mut g.base, left),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            } else if *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant) == 0xFFFFFFFF {
                Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                    this,
                    kX64Movl,
                    OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                    OperandGenerator::Use(&raw mut g.base, left),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            } else if u32::MIN as usize <= *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant)
                && *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant) <= u32::MAX as usize
            {
                Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                    this,
                    kX64And32,
                    OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                    OperandGenerator::UseRegister(&raw mut g.base, left),
                    OperandGenerator::UseImmediate(
                        &raw mut g.base,
                        *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant) as i32,
                    ),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        VisitBinop(this, node, kX64And);
    }

    pub unsafe fn VisitWord32Or(this: *mut Self, node: OpIndex) { VisitBinop(this, node, kX64Or32); }

    pub unsafe fn VisitWord64Or(this: *mut Self, node: OpIndex) { VisitBinop(this, node, kX64Or); }

    pub unsafe fn VisitWord32Xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut constant = TryGetRightWordConstant(this, node);
        if constant.__Cr_to_bool_const_b2e93() {
            if *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant) == usize::MAX {
                Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                    this,
                    kX64Not32,
                    OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                    OperandGenerator::UseRegister(
                        &raw mut g.base,
                        Operation::input((*this).base.Get(V_AnyOrNone::new_OpIndex(node)), 0),
                    ),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        VisitBinop(this, node, kX64Xor32);
    }

    pub unsafe fn VisitWord64Xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut constant = TryGetRightWordConstant(this, node);
        if constant.__Cr_to_bool_const_b2e93() {
            if *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant) == usize::MAX {
                Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                    this,
                    kX64Not,
                    OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                    OperandGenerator::UseRegister(
                        &raw mut g.base,
                        Operation::input((*this).base.Get(V_AnyOrNone::new_OpIndex(node)), 0),
                    ),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        VisitBinop(this, node, kX64Xor);
    }

    pub unsafe fn VisitStackPointerGreaterThan_FlagsContinuation_ptr(
        this: *mut Self,
        node: OpIndex,
        cont: *mut FlagsContinuation,
    ) {
        let op = (*this).base.Cast::<StackPointerGreaterThanOp>(V_AnyOrNone::new_OpIndex(node));
        let mut opcode =
            kArchStackPointerGreaterThan | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>((*op).kind);
        let effect_level = Self::GetEffectLevel_FlagsContinuation_ptr(this, node, cont);
        let mut g = X64OperandGenerator::new(this);
        let value = StackPointerGreaterThanOp::stack_limit(op).base;
        if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, kX64Cmp, node, value, effect_level) {
            // GetEffectiveAddressMemoryOperand can create at most 3 inputs.
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                value,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                operand_generator_register_use_kind::kUseRegister,
            );
            opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
            Self::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
                this,
                opcode,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                input_count,
                &raw mut inputs as *mut InstructionOperand,
                cont,
            );
        } else {
            Self::EmitWithContinuation_u32_InstructionOperand_FlagsContinuation_ptr(
                this,
                opcode,
                OperandGenerator::UseRegister(&raw mut g.base, value),
                cont,
            );
        }
    }
}

/// Shared routine for multiple 32-bit shift operations.
pub unsafe fn VisitWord32Shift(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Cast::<ShiftOp>(V_AnyOrNone::new_OpIndex(node));
    let mut left = ShiftOp::left::<Word>(op);
    let right = ShiftOp::right(op);
    let mut left64 = V::<WordWithBits<64>>::new();
    if OperationMatcher::MatchTruncateWord64ToWord32(
        selector as *const OperationMatcher,
        V::<Any>::new_T::<Word>(left),
        ValueMatch_Word64_1::new(&raw mut left64),
    ) {
        left = V::<Word>::new_T::<WordWithBits<64>>(left64);
    }
    if X64OperandGenerator::CanBeImmediate(&raw mut g, right.base) {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            opcode,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, left.base),
            OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            opcode,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, left.base),
            OperandGenerator::UseFixed(&raw mut g.base, right.base, rcx),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

/// Shared routine for multiple 64-bit shift operations.
pub unsafe fn VisitWord64Shift(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Cast::<ShiftOp>(V_AnyOrNone::new_OpIndex(node));
    let left = ShiftOp::left::<Word>(op);
    let right = ShiftOp::right(op);
    if X64OperandGenerator::CanBeImmediate(&raw mut g, right.base) {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            opcode,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, left.base),
            OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            opcode,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, left.base),
            OperandGenerator::UseFixed(&raw mut g.base, right.base, rcx),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

/// Shared routine for multiple shift operations with continuation.
pub unsafe fn TryVisitWordShift(
    selector: *mut InstructionSelector,
    node: OpIndex,
    bits: i32,
    opcode: ArchOpcode,
    cont: *mut FlagsContinuation,
) -> bool {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Cast::<ShiftOp>(V_AnyOrNone::new_OpIndex(node));
    let left = ShiftOp::left::<Word>(op);
    let right = ShiftOp::right(op);
    // If the shift count is 0, the flags are not affected.
    if !X64OperandGenerator::CanBeImmediate(&raw mut g, right.base)
        || (X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, right.base) & bits.wrapping_sub(1)) == 0
    {
        return false;
    }
    let mut output = OperandGenerator::DefineSameAsFirst(&raw mut g.base, node);
    let mut inputs = rt::room!([InstructionOperand; 2]);
    rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
        *e_1 = InstructionOperand::new()
    });
    inputs[0] = OperandGenerator::UseRegister(&raw mut g.base, left.base);
    inputs[1] = OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right.base);
    InstructionSelector::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
        selector,
        opcode,
        1,
        &raw mut output,
        2,
        &raw mut inputs as *mut InstructionOperand,
        cont,
    );
    true
}

pub unsafe fn EmitLea(
    selector: *mut InstructionSelector,
    mut opcode: u32,
    result: OpIndex,
    index: OpIndex,
    scale: i32,
    base: OpIndex,
    displacement: isize,
    displacement_mode: DisplacementMode,
) {
    let mut g = X64OperandGenerator::new(selector);
    let mut inputs = rt::room!([InstructionOperand; 4]);
    rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
        *e_1 = InstructionOperand::new()
    });
    let mut input_count: usize = 0;
    let mode = X64OperandGenerator::GenerateMemoryOperandInputs(
        &raw mut g,
        OptionalOpIndex::new_OpIndex(index),
        scale,
        base,
        displacement,
        displacement_mode,
        &raw mut inputs as *mut InstructionOperand,
        &raw mut input_count,
        operand_generator_register_use_kind::kUseRegister,
    );
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
    });
    outputs[0] = OperandGenerator::DefineAsRegister(&raw mut g.base, result);
    opcode = AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(mode) | opcode;
    InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
        selector,
        opcode,
        1,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        &raw mut inputs as *mut InstructionOperand,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

impl InstructionSelector {
    pub unsafe fn VisitWord32Shl(this: *mut Self, node: OpIndex) {
        let mut plus_one = false;
        let mut index = OpIndex::new();
        let mut scale: i32 = 0;
        if MatchScaledIndex(this, node, &raw mut index, &raw mut scale, &raw mut plus_one) {
            let base: OpIndex = if plus_one { index } else { OpIndex::new() };
            EmitLea(this, kX64Lea32, node, index, scale, base, 0, kPositiveDisplacement);
            return;
        }
        VisitWord32Shift(this, node, kX64Shl32);
    }

    pub unsafe fn VisitWord64Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        // TODO(nicohartmann,dmercadier): Port the Int64ScaleMatcher part of the
        // Turbofan version. This is used in the builtin pipeline.
        let shift = Operation::Cast_const::<ShiftOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let left = ShiftOp::left::<Word>(shift).base;
        let right = ShiftOp::right(shift).base;
        let mut cst: i32 = 0;
        if (Operation::turboshaft_Is_const_1005_782df::<
            { turboshaft_mask_73b94 },
            { OpMaskT_ChangeOp_0baf::turboshaft_value_648f5 },
        >((*this).base.Get(V_AnyOrNone::new_OpIndex(left)))
            || Operation::turboshaft_Is_const_1005_782df::<
                { turboshaft_mask_73b94 },
                { OpMaskT_ChangeOp_8732::turboshaft_value_684d9 },
            >((*this).base.Get(V_AnyOrNone::new_OpIndex(left))))
            && (*this).base.MatchIntegralWord32Constant_i32_ptr(V::<Any>::new_OpIndex(right), &raw mut cst)
            && base_IsInRange_T_T_T_20_45e13(cst, 32, 63)
        {
            // There's no need to sign/zero-extend to 64-bit if we shift out the
            // upper 32 bits anyway.
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64Shl,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    Operation::input((*this).base.Get(V_AnyOrNone::new_OpIndex(left)), 0),
                ),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        VisitWord64Shift(this, node, kX64Shl);
    }

    pub unsafe fn VisitWord32Shr(this: *mut Self, node: OpIndex) { VisitWord32Shift(this, node, kX64Shr32); }
}

#[inline]
pub unsafe fn AddDisplacementToAddressingMode(mode: AddressingMode) -> AddressingMode {
    match mode {
        kMode_MR => return kMode_MRI,
        kMode_MR1 => return kMode_MR1I,
        kMode_MR2 => return kMode_MR2I,
        kMode_MR4 => return kMode_MR4I,
        kMode_MR8 => return kMode_MR8I,
        kMode_M1 => return kMode_M1I,
        kMode_M2 => return kMode_M2I,
        kMode_M4 => return kMode_M4I,
        kMode_M8 => return kMode_M8I,
        kMode_None | kMode_MRI | kMode_MR1I | kMode_MR2I | kMode_MR4I | kMode_MR8I | kMode_M1I | kMode_M2I
        | kMode_M4I | kMode_M8I | kMode_Root | kMode_MCR | kMode_MCRI => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// {node} should be a right shift. If its input is a 64-bit Load and {node}
/// shifts it to the right by 32 bits, then this function emits a 32-bit Load of
/// the high bits only (allowing 1. to load fewer bits and 2. to get rid of the
/// shift).
pub unsafe fn TryEmitLoadForLoadWord64AndShiftRight(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: u32,
) -> bool {
    let shift = Operation::Cast_const::<ShiftOp>((*selector).base.Get(V_AnyOrNone::new_OpIndex(node)));
    let mut g = X64OperandGenerator::new(selector);
    if InstructionSelector::CanCover(selector, node, ShiftOp::left::<Word>(shift).base)
        && Operation::turboshaft_Is_const_1005_d8ecd::<{ OperationT::<LoadOp>::turboshaft_opcode_52898 }>(
            (*selector).base.Get(V_AnyOrNone::new_T::<Word>(ShiftOp::left::<Word>(shift))),
        )
        && (*selector).base.MatchIntegralWord32Constant(V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(shift)), 32)
    {
        // Just load and sign-extend the interesting 4 bytes instead. This happens,
        // for example, when we're loading and untagging SMIs.
        let mut m = TryMatchBaseWithScaledIndexAndDisplacement64(selector, ShiftOp::left::<Word>(shift).base);
        if __optional_storage_base_7d5e::__Cr_has_value_const_8f61d(&raw const m.base.base.base.base.base)
            && ((*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                .displacement
                == 0
                || ValueFitsIntoImmediate(
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .displacement,
                ))
        {
            let temps: *mut InstructionOperand = std::ptr::null_mut::<InstructionOperand>();
            let temp_count: usize = 0;
            let reg_kind = operand_generator_register_use_kind::kUseRegister;
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let mut mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                ShiftOp::left::<Word>(shift).base,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                reg_kind,
            );
            if (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                .displacement
                == 0
            {
                // Make sure that the addressing mode indicates the presence of an
                // immediate displacement. It seems that we never use M1 and M2, but we
                // handle them here anyways.
                mode = AddDisplacementToAddressingMode(mode);
                *(&raw mut inputs as *mut InstructionOperand).add({
                    let v_2 = input_count;
                    input_count = v_2.wrapping_add(1);
                    v_2
                }) = ImmediateOperand::new(ImmediateOperand::INLINE_INT32, 4).base;
            } else {
                // In the case that the base address was zero, the displacement will be
                // in a register and replacing it with an immediate is not allowed. This
                // usually only happens in dead code anyway.
                if !(*(&raw mut inputs as *mut InstructionOperand).add(input_count.wrapping_sub(1))).IsImmediate() {
                    return false;
                }
                let mut displacement: i32 = 0;
                if SignedAddOverflow32(
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .displacement as i32,
                    4,
                    &raw mut displacement,
                ) || !ValueFitsIntoImmediate(displacement as isize)
                {
                    return false;
                }
                *(&raw mut inputs as *mut InstructionOperand).add(input_count.wrapping_sub(1)) =
                    ImmediateOperand::new(ImmediateOperand::INLINE_INT32, displacement).base;
            }
            let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineAsRegister(&raw mut g.base, node)];
            let code = opcode | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(mode);
            InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                selector,
                code,
                1,
                &raw mut outputs as *mut InstructionOperand,
                input_count,
                &raw mut inputs as *mut InstructionOperand,
                temp_count,
                temps,
            );
            return true;
        }
    }
    false
}

impl InstructionSelector {
    pub unsafe fn VisitWord64Shr(this: *mut Self, node: OpIndex) {
        if TryEmitLoadForLoadWord64AndShiftRight(this, node, kX64Movl) {
            return;
        }
        VisitWord64Shift(this, node, kX64Shr);
    }

    pub unsafe fn VisitWord32Sar(this: *mut Self, node: OpIndex) { VisitWord32Shift(this, node, kX64Sar32); }

    pub unsafe fn VisitWord64Sar(this: *mut Self, node: OpIndex) {
        if TryEmitLoadForLoadWord64AndShiftRight(this, node, kX64Movsxlq) {
            return;
        }
        VisitWord64Shift(this, node, kX64Sar);
    }

    pub unsafe fn VisitWord32Rol(this: *mut Self, node: OpIndex) { VisitWord32Shift(this, node, kX64Rol32); }

    pub unsafe fn VisitWord64Rol(this: *mut Self, node: OpIndex) { VisitWord64Shift(this, node, kX64Rol); }

    pub unsafe fn VisitWord32Ror(this: *mut Self, node: OpIndex) { VisitWord32Shift(this, node, kX64Ror32); }

    pub unsafe fn VisitWord64Ror(this: *mut Self, node: OpIndex) { VisitWord64Shift(this, node, kX64Ror); }

    pub unsafe fn VisitWord32ReverseBits(this: *mut Self, node: OpIndex) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitWord64ReverseBits(this: *mut Self, node: OpIndex) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitWord64ReverseBytes(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<WordUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64Bswap,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, WordUnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitWord32ReverseBytes(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<WordUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64Bswap32,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, WordUnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitSimd128ReverseBytes(this: *mut Self, node: OpIndex) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitInt32Add(this: *mut Self, node: OpIndex) {
        let add = (*this).base.Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(node));
        let mut left = WordBinopOp::left_Word(add).base;
        let mut right = WordBinopOp::right_Word(add).base;
        // No need to truncate the values before Int32Add.
        let mut left64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::MatchTruncateWord64ToWord32(
            this as *const OperationMatcher,
            V::<Any>::new_OpIndex(left),
            ValueMatch_Word64_1::new(&raw mut left64),
        ) {
            left = left64.base;
        }
        let mut right64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::MatchTruncateWord64ToWord32(
            this as *const OperationMatcher,
            V::<Any>::new_OpIndex(right),
            ValueMatch_Word64_1::new(&raw mut right64),
        ) {
            right = right64.base;
        }
        // Try to match the Add to a leal pattern
        let mut m = TryMatchBaseWithScaledIndexAndDisplacement64ForWordBinop(this, left, right, true);
        if __optional_storage_base_7d5e::__Cr_has_value_const_8f61d(&raw const m.base.base.base.base.base) {
            if ValueFitsIntoImmediate(
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                    .displacement,
            ) {
                EmitLea(
                    this,
                    kX64Lea32,
                    node,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .index,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .scale,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .base,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .displacement,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut m))
                        .displacement_mode,
                );
                return;
            }
        }
        // No leal pattern match, use addl
        VisitBinop(this, node, kX64Add32);
    }

    pub unsafe fn VisitInt64Add(this: *mut Self, node: OpIndex) {
        // Try to match the Add to a leaq pattern
        let mut match_ = TryMatchBaseWithScaledIndexAndDisplacement64(this, node);
        if __Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_to_bool_const_7821f(&raw const match_) {
            if ValueFitsIntoImmediate(
                (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(&raw mut match_))
                    .displacement,
            ) {
                EmitLea(
                    this,
                    kX64Lea,
                    node,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                        &raw mut match_,
                    ))
                    .index,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                        &raw mut match_,
                    ))
                    .scale,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                        &raw mut match_,
                    ))
                    .base,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                        &raw mut match_,
                    ))
                    .displacement,
                    (*__Cr_optional_15d95::<BaseWithScaledIndexAndDisplacementMatch>::__Cr_op_arrow_35013(
                        &raw mut match_,
                    ))
                    .displacement_mode,
                );
                return;
            }
        }
        // No leal pattern match, use addq
        VisitBinop(this, node, kX64Add);
    }

    pub unsafe fn VisitInt64AddWithOverflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::FindProjection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::ForSet(kOverflow, ovf.value());
            VisitBinop_FlagsContinuation_ptr(this, node, kX64Add, &raw mut cont);
            return;
        }
        rt::local!(cont, FlagsContinuation);
        FlagsContinuation::ctor(cont);
        VisitBinop_FlagsContinuation_ptr(this, node, kX64Add, cont);
    }

    pub unsafe fn VisitInt32Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let (left, right) = Self::Inputs_WordBinopOp(this, node).parts_6e6d8();
        if X64OperandGenerator::CanBeImmediate(&raw mut g, right.base) {
            let imm = X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, right.base);
            // This is guaranteed by the InstructionSelectionNormalizationReducer. If
            // this DCHECK fails, it indicates a missed optimization only.
            // Omit truncation and turn subtractions of constant values into immediate
            // "leal" instructions by negating the value.
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64Lea32 | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(kMode_MRI),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, left.base),
                OperandGenerator::TempImmediate(&raw mut g.base, NegateWithWraparound_i32(imm)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        if (*this).base.MatchIntegralZero(left) {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64Neg32,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, right.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        VisitBinop(this, node, kX64Sub32);
    }

    pub unsafe fn VisitInt64Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let binop = Operation::Cast_const::<WordBinopOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        if (*this).base.MatchIntegralZero(V::<Any>::new_T::<Word>(WordBinopOp::left_Word(binop))) {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64Neg,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, WordBinopOp::right_Word(binop).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut constant = TryGetRightWordConstant(this, node);
        if constant.__Cr_to_bool_const_b2e93() {
            let immediate_value =
                (*__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut constant)).wrapping_neg() as isize;
            // This is guaranteed by the InstructionSelectionNormalizationReducer. If
            // this DCHECK fails, it indicates a missed optimization only.
            if ValueFitsIntoImmediate(immediate_value) {
                // Turn subtractions of constant values into immediate "leaq" instructions
                // by negating the value.
                Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                    this,
                    kX64Lea | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(kMode_MRI),
                    OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                    OperandGenerator::UseRegister(&raw mut g.base, WordBinopOp::left_Word(binop).base),
                    OperandGenerator::TempImmediate(&raw mut g.base, immediate_value as i32),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
                return;
            }
        }
        VisitBinop(this, node, kX64Sub);
    }

    pub unsafe fn VisitInt64SubWithOverflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::FindProjection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::ForSet(kOverflow, ovf.value());
            VisitBinop_FlagsContinuation_ptr(this, node, kX64Sub, &raw mut cont);
            return;
        }
        rt::local!(cont, FlagsContinuation);
        FlagsContinuation::ctor(cont);
        VisitBinop_FlagsContinuation_ptr(this, node, kX64Sub, cont);
    }
}

pub unsafe fn VisitMul(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (mut left, mut right) = InstructionSelector::Inputs_WordBinopOp(selector, node).parts_6e6d8();
    if X64OperandGenerator::CanBeImmediate(&raw mut g, right.base) {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            opcode,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::Use(&raw mut g.base, left.base),
            OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        if g.CanBeBetterLeftOperand(right.base) {
            __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
        }
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            opcode,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, left.base),
            OperandGenerator::Use(&raw mut g.base, right.base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn VisitMulHigh(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (mut left, mut right) = InstructionSelector::Inputs_WordBinopOp(selector, node).parts_6e6d8();
    if InstructionSelector::IsLive(selector, left.base) && !InstructionSelector::IsLive(selector, right.base) {
        __Cr_swap_T_T_41_4e003::<V<Any>>(&raw mut left, &raw mut right);
    }
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempRegister_Register(&raw mut g.base, rax)];
    // TODO(turbofan): We use UseUniqueRegister here to improve register
    // allocation.
    InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
        selector,
        opcode,
        OperandGenerator::DefineAsFixed(&raw mut g.base, node, rdx),
        OperandGenerator::UseFixed(&raw mut g.base, left.base, rax),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, right.base),
        rt::len(&raw const temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

pub unsafe fn VisitDiv(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (left, right) = InstructionSelector::Inputs_WordBinopOp(selector, node).parts_6e6d8();
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempRegister_Register(&raw mut g.base, rdx)];
    InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
        selector,
        opcode,
        OperandGenerator::DefineAsFixed(&raw mut g.base, node, rax),
        OperandGenerator::UseFixed(&raw mut g.base, left.base, rax),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, right.base),
        rt::len(&raw const temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

pub unsafe fn VisitMod(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let (left, right) = InstructionSelector::Inputs_WordBinopOp(selector, node).parts_6e6d8();
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempRegister_Register(&raw mut g.base, rax)];
    InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
        selector,
        opcode,
        OperandGenerator::DefineAsFixed(&raw mut g.base, node, rdx),
        OperandGenerator::UseFixed(&raw mut g.base, left.base, rax),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, right.base),
        rt::len(&raw const temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

impl InstructionSelector {
    pub unsafe fn VisitInt32Mul(this: *mut Self, node: OpIndex) {
        let mut m = TryMatchScaledIndex32(this, node, true);
        if m.__Cr_to_bool_const_b2e93() {
            EmitLea(
                this,
                kX64Lea32,
                node,
                (*__Cr_optional_15d95::<ScaledIndexMatch>::__Cr_op_arrow_020a9(&raw mut m)).index,
                (*__Cr_optional_15d95::<ScaledIndexMatch>::__Cr_op_arrow_020a9(&raw mut m)).scale,
                (*__Cr_optional_15d95::<ScaledIndexMatch>::__Cr_op_arrow_020a9(&raw mut m)).base,
                0,
                kPositiveDisplacement,
            );
            return;
        }
        VisitMul(this, node, kX64Imul32);
    }

    pub unsafe fn VisitInt32MulWithOverflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::FindProjection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::ForSet(kOverflow, ovf.value());
            VisitBinop_FlagsContinuation_ptr(this, node, kX64Imul32, &raw mut cont);
            return;
        }
        rt::local!(cont, FlagsContinuation);
        FlagsContinuation::ctor(cont);
        VisitBinop_FlagsContinuation_ptr(this, node, kX64Imul32, cont);
    }

    pub unsafe fn VisitInt64Mul(this: *mut Self, node: OpIndex) {
        let mut m = TryMatchScaledIndex64(this, node, true);
        if m.__Cr_to_bool_const_b2e93() {
            EmitLea(
                this,
                kX64Lea,
                node,
                (*__Cr_optional_15d95::<ScaledIndexMatch>::__Cr_op_arrow_020a9(&raw mut m)).index,
                (*__Cr_optional_15d95::<ScaledIndexMatch>::__Cr_op_arrow_020a9(&raw mut m)).scale,
                (*__Cr_optional_15d95::<ScaledIndexMatch>::__Cr_op_arrow_020a9(&raw mut m)).base,
                0,
                kPositiveDisplacement,
            );
            return;
        }
        VisitMul(this, node, kX64Imul);
    }

    pub unsafe fn VisitInt64MulWithOverflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::FindProjection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::ForSet(kOverflow, ovf.value());
            VisitBinop_FlagsContinuation_ptr(this, node, kX64Imul, &raw mut cont);
            return;
        }
        rt::local!(cont, FlagsContinuation);
        FlagsContinuation::ctor(cont);
        VisitBinop_FlagsContinuation_ptr(this, node, kX64Imul, cont);
    }

    pub unsafe fn VisitInt32MulHigh(this: *mut Self, node: OpIndex) { VisitMulHigh(this, node, kX64ImulHigh32); }

    pub unsafe fn VisitInt64MulHigh(this: *mut Self, node: OpIndex) {
        // We only need half of the result, but the machine instruction is the same
        // as the wide (128 bit result) version.
        VisitMulHigh(this, node, kX64ImulWide);
    }

    pub unsafe fn VisitWord64MulWide(this: *mut Self, node: OpIndex, is_signed: bool) {
        let mut g = X64OperandGenerator::new(this);
        let mut inputs = rt::room!([InstructionOperand; 4]);
        rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut input_count: usize = 0;
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut opcode: u32 = if is_signed { kX64ImulWide } else { kX64UmulWide };
        let op = Operation::Cast_const::<Word64MulWideOp>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let lhs = Word64MulWideOp::left(op);
        let rhs = Word64MulWideOp::right(op);
        *(&raw mut inputs as *mut InstructionOperand).add({
            let v_3 = input_count;
            input_count = v_3.wrapping_add(1);
            v_3
        }) = OperandGenerator::UseFixed(&raw mut g.base, lhs.base, rax);
        let effect_level = Self::GetEffectLevel(this, node);
        if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, rhs.base, effect_level) {
            // TODO(524854780): Fix unsafe splits at instruction start position, then
            // remove the kUseUniqueRegister constraint here.
            let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                rhs.base,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                operand_generator_register_use_kind::kUseUniqueRegister,
            );
            opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
        } else {
            // TODO(524854780): Fix unsafe splits at instruction start position, then
            // switch to {g.Use(rhs)} here.
            *(&raw mut inputs as *mut InstructionOperand).add({
                let v_4 = input_count;
                input_count = v_4.wrapping_add(1);
                v_4
            }) = OperandGenerator::UseUnique(&raw mut g.base, rhs.base);
        }
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_5| {
            *e_5 = InstructionOperand::new()
        });
        let mut temp_count: usize = 0;
        let out_low = Self::FindProjection(this, node, 0);
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) = OperandGenerator::DefineAsFixed(
            &raw mut g.base,
            if out_low.base.valid() { out_low.value() } else { node },
            rax,
        );
        output_count = output_count.wrapping_add(1);
        let out_high = Self::FindProjection(this, node, 1);
        if out_high.base.valid() && Self::IsUsed(this, out_high.value()) {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsFixed(&raw mut g.base, out_high.value(), rdx);
            output_count = output_count.wrapping_add(1);
        } else {
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::TempRegister_Register(&raw mut g.base, rdx);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }
}

pub unsafe fn VisitWideAddSub(selector: *mut InstructionSelector, node: OpIndex, is_add: bool) {
    let mut g = X64OperandGenerator::new(selector);
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 2]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    let op = Operation::Cast_const::<Word64AddSub128BinopOp>((*selector).base.Get(V_AnyOrNone::new_OpIndex(node)));
    let left_low = Word64AddSub128BinopOp::left_low(op);
    let left_high = Word64AddSub128BinopOp::left_high(op);
    let right_low = Word64AddSub128BinopOp::right_low(op);
    let right_high = Word64AddSub128BinopOp::right_high(op);
    // Note: we're about to shuffle the order of operands. The incoming IR node
    // has order a_low, a_high, b_low, b_high; to conveniently support the case
    // where we can fall back to a plain 64-bit operation because {out_high} is
    // unused, we define the codegen op to take its inputs in order a_low, b_low,
    // a_high, b_high.
    let mut opcode: u32 = if is_add { kX64Add128 } else { kX64Sub128 };
    let mut opcode_no_high: u32 = if is_add { kX64Add } else { kX64Sub };
    // a_low.
    *(inputs as *mut InstructionOperand).add({
        let v_3 = input_count;
        input_count = v_3.wrapping_add(1);
        v_3
    }) = OperandGenerator::UseRegister(&raw mut g.base, left_low.base);
    // b_low.
    let b_low = right_low;
    let effect_level = InstructionSelector::GetEffectLevel(selector, node);
    if X64OperandGenerator::CanBeImmediate(&raw mut g, b_low.base) {
        *(inputs as *mut InstructionOperand).add({
            let v_4 = input_count;
            input_count = v_4.wrapping_add(1);
            v_4
        }) = OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, b_low.base);
    } else if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, b_low.base, effect_level) {
        let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
            &raw mut g,
            b_low.base,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            operand_generator_register_use_kind::kUseRegister,
        );
        opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
        opcode_no_high |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
    } else {
        *(inputs as *mut InstructionOperand).add({
            let v_5 = input_count;
            input_count = v_5.wrapping_add(1);
            v_5
        }) = OperandGenerator::UseRegister(&raw mut g.base, b_low.base);
    }
    let out_low =
        OptionalV::<WordWithBits<64>>::new_OptionalOpIndex(InstructionSelector::FindProjection(selector, node, 0));
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) = OperandGenerator::DefineSameAsFirst(
        &raw mut g.base,
        if out_low.base.base.valid() { out_low.value().base } else { node },
    );
    output_count = output_count.wrapping_add(1);
    let out_high =
        OptionalV::<WordWithBits<64>>::new_OptionalOpIndex(InstructionSelector::FindProjection(selector, node, 1));
    if !out_high.base.base.valid() || !InstructionSelector::IsUsed(selector, out_high.value().base) {
        InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            selector,
            opcode_no_high,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        return;
    }
    // a_high.
    let a_high_index = input_count as i32;
    *(inputs as *mut InstructionOperand).add({
        let v_6 = input_count;
        input_count = v_6.wrapping_add(1);
        v_6
    }) = OperandGenerator::UseRegister(&raw mut g.base, left_high.base);
    // b_high.
    if X64OperandGenerator::CanBeImmediate(&raw mut g, right_high.base) {
        *(inputs as *mut InstructionOperand).add({
            let v_7 = input_count;
            input_count = v_7.wrapping_add(1);
            v_7
        }) = OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right_high.base);
    } else if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, right_high.base, effect_level) {
        let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
            &raw mut g,
            right_high.base,
            inputs as *mut InstructionOperand,
            &raw mut input_count,
            operand_generator_register_use_kind::kUseUniqueRegister,
        );
        opcode |= BitField_i32_23_9::base_encode_i32_4bdc3::<
            { BitField_i32_23_9::base_kMax_140e4 },
            { base_kShift_ac8b2 },
        >(addressing_mode as i32);
    } else {
        *(inputs as *mut InstructionOperand).add({
            let v_8 = input_count;
            input_count = v_8.wrapping_add(1);
            v_8
        }) = OperandGenerator::UseUniqueRegister(&raw mut g.base, right_high.base);
    }
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
        OperandGenerator::DefineSameAsInput(&raw mut g.base, out_high.value().base, a_high_index);
    output_count = output_count.wrapping_add(1);
    InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
        selector,
        opcode,
        output_count,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        inputs as *mut InstructionOperand,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

impl InstructionSelector {
    pub unsafe fn VisitUint64Add128(this: *mut Self, node: OpIndex) { VisitWideAddSub(this, node, true); }

    pub unsafe fn VisitUint64Sub128(this: *mut Self, node: OpIndex) { VisitWideAddSub(this, node, false); }

    pub unsafe fn VisitUint64Add3WithCarry(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        rt::local!(inputs, [InstructionOperand; 8]);
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
        let mut input_count: usize = 0;
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let op = Operation::Cast_const::<Word64Add3Op>((*this).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut opcode = kX64Add64_3;
        *(inputs as *mut InstructionOperand).add({
            let v_3 = input_count;
            input_count = v_3.wrapping_add(1);
            v_3
        }) = OperandGenerator::UseRegister(&raw mut g.base, Word64Add3Op::first(op).base);
        let b = Word64Add3Op::second(op);
        let effect_level = Self::GetEffectLevel(this, node);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, b.base) {
            *(inputs as *mut InstructionOperand).add({
                let v_4 = input_count;
                input_count = v_4.wrapping_add(1);
                v_4
            }) = OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, b.base);
        } else if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, b.base, effect_level) {
            let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                b.base,
                inputs as *mut InstructionOperand,
                &raw mut input_count,
                operand_generator_register_use_kind::kUseUniqueRegister,
            );
            opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v_5 = input_count;
                input_count = v_5.wrapping_add(1);
                v_5
            }) = OperandGenerator::UseUnique(&raw mut g.base, b.base);
        }
        *(inputs as *mut InstructionOperand).add({
            let v_6 = input_count;
            input_count = v_6.wrapping_add(1);
            v_6
        }) = OperandGenerator::UseUniqueRegister(&raw mut g.base, Word64Add3Op::third(op).base);
        let out_low = Self::FindProjection(this, node, 0);
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) = OperandGenerator::DefineSameAsFirst(
            &raw mut g.base,
            if out_low.base.valid() { out_low.value() } else { node },
        );
        output_count = output_count.wrapping_add(1);
        let out_high = Self::FindProjection(this, node, 1);
        if out_high.base.valid() && Self::IsUsed(this, out_high.value()) {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsRegister(&raw mut g.base, out_high.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            input_count,
            inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitInt32Div(this: *mut Self, node: OpIndex) { VisitDiv(this, node, kX64Idiv32); }

    pub unsafe fn VisitInt64Div(this: *mut Self, node: OpIndex) { VisitDiv(this, node, kX64Idiv); }

    pub unsafe fn VisitUint32Div(this: *mut Self, node: OpIndex) { VisitDiv(this, node, kX64Udiv32); }

    pub unsafe fn VisitUint64Div(this: *mut Self, node: OpIndex) { VisitDiv(this, node, kX64Udiv); }

    pub unsafe fn VisitInt32Mod(this: *mut Self, node: OpIndex) { VisitMod(this, node, kX64Idiv32); }

    pub unsafe fn VisitInt64Mod(this: *mut Self, node: OpIndex) { VisitMod(this, node, kX64Idiv); }

    pub unsafe fn VisitUint32Mod(this: *mut Self, node: OpIndex) { VisitMod(this, node, kX64Udiv32); }

    pub unsafe fn VisitUint64Mod(this: *mut Self, node: OpIndex) { VisitMod(this, node, kX64Udiv); }

    pub unsafe fn VisitUint32MulHigh(this: *mut Self, node: OpIndex) { VisitMulHigh(this, node, kX64UmulHigh32); }

    pub unsafe fn VisitUint64MulHigh(this: *mut Self, node: OpIndex) {
        // We only need half of the result, but the machine instruction is the same
        // as the wide (128 bit result) version.
        VisitMulHigh(this, node, kX64UmulWide);
    }

    /// TryTruncateFloat32ToInt64 and TryTruncateFloat64ToInt64 operations attempt
    /// truncation from 32|64-bit float to 64-bit integer by performing roughly the
    /// following steps:
    /// 1. Round the original FP value to zero, store in `rounded`;
    /// 2. Convert the original FP value to integer;
    /// 3. Convert the integer value back to floating point, store in
    /// `converted_back`;
    /// 4. If `rounded` == `converted_back`:
    ///      Set Projection(1) := 1;   -- the value was in range
    ///    Else:
    ///      Set Projection(1) := 0;   -- the value was out of range
    pub unsafe fn VisitTryTruncateFloat32ToInt64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<TryChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::UseRegister(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::FindProjection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsRegister(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::TempSimd128Register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kSSEFloat32ToInt64,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    /// TryTruncateFloatNNToUintDD operations attempt truncation from NN-bit
    /// float to DD-bit integer by using ConvertFloatToUintDD macro instructions.
    /// It performs a float-to-int instruction, rounding to zero and tests whether
    /// the result is positive integer (the default, fast case), which means the
    /// value is in range. Then, we set Projection(1) := 1. Else, we perform
    /// additional subtraction, conversion and (in case the value was originally
    /// negative, but still within range) we restore it and set Projection(1) := 1.
    /// In all other cases we set Projection(1) := 0, denoting value out of range.
    pub unsafe fn VisitTryTruncateFloat64ToUint32(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<TryChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::UseRegister(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::FindProjection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsRegister(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kSSEFloat64ToUint32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitTryTruncateFloat32ToUint64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<TryChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::UseRegister(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::FindProjection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsRegister(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kSSEFloat32ToUint64,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitTryTruncateFloat64ToUint64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<TryChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::UseRegister(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::FindProjection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsRegister(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kSSEFloat64ToUint64,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitTryTruncateFloat64ToInt64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<TryChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::UseRegister(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::FindProjection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsRegister(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::TempSimd128Register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kSSEFloat64ToInt64,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitTryTruncateFloat64ToInt32(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<TryChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut inputs: [InstructionOperand; 1] =
            [OperandGenerator::UseRegister(&raw mut g.base, TryChangeOp::input(op).base)];
        let mut outputs = rt::room!([InstructionOperand; 2]);
        rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut temps = rt::room!([InstructionOperand; 1]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_2| {
            *e_2 = InstructionOperand::new()
        });
        let mut output_count: usize = 0;
        let mut temp_count: usize = 0;
        *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
            OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        output_count = output_count.wrapping_add(1);
        let success_output = Self::FindProjection(this, node, 1);
        if success_output.base.valid() {
            *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
                OperandGenerator::DefineAsRegister(&raw mut g.base, success_output.value());
            output_count = output_count.wrapping_add(1);
            *(&raw mut temps as *mut InstructionOperand).add(temp_count) =
                OperandGenerator::TempSimd128Register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kSSEFloat64ToInt32,
            output_count,
            &raw mut outputs as *mut InstructionOperand,
            1,
            &raw mut inputs as *mut InstructionOperand,
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitChangeInt32ToInt64(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<ChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let value = ChangeOp::input::<UntaggedUnion<Word, Float>>(op);
        if Self::IsLoadOrLoadImmutable(this, value.base) && Self::CanCover(this, node, value.base) {
            let load_rep = InstructionSelector_LoadView::loaded_rep(&Self::load_view(this, value.base));
            let rep = load_rep.representation();
            let mut opcode: u32 = match rep {
                machine_representation::kBit | machine_representation::kWord8 => {
                    if load_rep.IsSigned() {
                        kX64Movsxbq
                    } else {
                        kX64Movzxbq
                    }
                }
                machine_representation::kWord16 => {
                    if load_rep.IsSigned() {
                        kX64Movsxwq
                    } else {
                        kX64Movzxwq
                    }
                }
                machine_representation::kWord32
                | machine_representation::kWord64
                | machine_representation::kTaggedSigned
                | machine_representation::kTagged
                | machine_representation::kTaggedPointer => {
                    // ChangeInt32ToInt64 must interpret its input as a _signed_ 32-bit
                    // integer, so here we must sign-extend the loaded value in any case.
                    kX64Movsxlq
                }
                _ => rt::fatal!(V8_Fatal, c"unreachable code"),
            };
            let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineAsRegister(&raw mut g.base, node)];
            let mut input_count: usize = 0;
            let mut inputs = rt::room!([InstructionOperand; 3]);
            rt::construct_array(&raw mut inputs as *mut InstructionOperand, rt::len(&raw const inputs), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                value.base,
                &raw mut inputs as *mut InstructionOperand,
                &raw mut input_count,
                operand_generator_register_use_kind::kUseRegister,
            );
            opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(mode);
            Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                this,
                opcode,
                1,
                &raw mut outputs as *mut InstructionOperand,
                input_count,
                &raw mut inputs as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64Movsxlq,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, value.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn ZeroExtendsWord32ToWord64NoPhis(this: *mut Self, node: OpIndex) -> bool {
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        match (*op).opcode {
            opcode::kWordBinop => {
                let binop = Operation::Cast_const::<WordBinopOp>(op);
                if op_ne_MaybeRegisterRepresentation((*binop).rep.base.base, WordRepresentation::Word32().base.base) {
                    return false;
                }
                true
            }
            opcode::kShift => {
                let shift = Operation::Cast_const::<ShiftOp>(op);
                if op_ne_MaybeRegisterRepresentation((*shift).rep.base.base, WordRepresentation::Word32().base.base) {
                    return false;
                }
                true
            }
            opcode::kComparison => {
                let comparison = Operation::Cast_const::<ComparisonOp>(op);
                op_eq_MaybeRegisterRepresentation((*comparison).rep.base, RegisterRepresentation::Word32().base)
            }
            opcode::kProjection => {
                let projection = Operation::Cast_const::<ProjectionOp>(op);
                let binop = Operation::turboshaft_TryCast_const_1024_c504d::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 }>((*this).base.Get(V_AnyOrNone::new_T::<Any>(ProjectionOp::input(projection))));
                if !binop.is_null() {
                    return op_eq_MaybeRegisterRepresentation((*binop).rep.base.base, RegisterRepresentation::Word32().base);
                }
                false
            }
            opcode::kLoad => {
                let load = Operation::Cast_const::<LoadOp>(op);
                // The movzxbl/movsxbl/movzxwl/movsxwl/movl operations implicitly
                // zero-extend to 64-bit on x64, so the zero-extension is a no-op.
                match (*load).loaded_rep.ToMachineType().representation() {
                    machine_representation::kWord8 | machine_representation::kWord16 | machine_representation::kWord32 => return true,
                    _ => {}
                }
                false
            }
            opcode::kConstant => {
                let mut g = X64OperandGenerator::new(this);
                // Constants are loaded with movl or movq, or xorl for zero; see
                // CodeGenerator::AssembleMove. So any non-negative constant that fits
                // in a 32-bit signed integer is zero-extended to 64 bits.
                if X64OperandGenerator::CanBeImmediate(&raw mut g, node) {
                    return X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, node) >= 0;
                }
                false
            }
            opcode::kChange => (*this).base.turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_73b94 }, { OpMaskT_ChangeOp_da8f::turboshaft_value_07b30 }>(V_AnyOrNone::new_OpIndex(node)),
            _ => false,
        }
    }

    pub unsafe fn VisitChangeUint32ToUint64(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<ChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let value = ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base;
        if Self::ZeroExtendsWord32ToWord64(this, value, 0) {
            // These 32-bit operations implicitly zero-extend to 64-bit on x64, so the
            // zero-extension is a no-op.
            Self::EmitIdentity(this, node);
            return;
        }
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64Movl,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::Use(&raw mut g.base, value),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn VisitRO(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    InstructionSelector::Emit_u32_InstructionOperand_InstructionOperand_usize(
        selector,
        opcode,
        OperandGenerator::DefineAsRegister(&raw mut g.base, node),
        OperandGenerator::Use(&raw mut g.base, Operation::input(op, 0)),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

pub unsafe fn VisitRR(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    InstructionSelector::Emit_u32_InstructionOperand_InstructionOperand_usize(
        selector,
        opcode,
        OperandGenerator::DefineAsRegister(&raw mut g.base, node),
        OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

pub unsafe fn VisitRRO(selector: *mut InstructionSelector, node: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
        selector,
        opcode,
        OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
        OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
        OperandGenerator::Use(&raw mut g.base, Operation::input(op, 1)),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

pub unsafe fn VisitFloatBinop(
    selector: *mut InstructionSelector,
    node: OpIndex,
    mut avx_opcode: u32,
    mut sse_opcode: u32,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Cast::<FloatBinopOp>(V_AnyOrNone::new_OpIndex(node));
    let mut left = FloatBinopOp::left(op);
    let mut right = FloatBinopOp::right(op);
    rt::local!(inputs, [InstructionOperand; 8]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let mut input_count: usize = 0;
    let mut outputs = rt::room!([InstructionOperand; 1]);
    rt::construct_array(&raw mut outputs as *mut InstructionOperand, rt::len(&raw const outputs), |e_2| {
        *e_2 = InstructionOperand::new()
    });
    let mut output_count: usize = 0;
    let mut trapping_load = OpIndex::new();
    if left.base.op_eq(right.base) {
        // If both inputs refer to the same operand, enforce allocating a register
        // for both of them to ensure that we don't end up generating code like
        // this:
        //
        //   movss rax, [rbp-0x10]
        //   addss rax, [rbp-0x10]
        //   jo label
        let input = OperandGenerator::UseRegister(&raw mut g.base, left.base);
        let v_3 = input_count;
        input_count = v_3.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v_3) = input;
        let v_4 = input_count;
        input_count = v_4.wrapping_add(1);
        *(inputs as *mut InstructionOperand).add(v_4) = input;
    } else {
        let effect_level = InstructionSelector::GetEffectLevel(selector, node);
        if InstructionSelector::IsCommutative(selector, node)
            && (g.CanBeBetterLeftOperand(right.base)
                || X64OperandGenerator::CanBeMemoryOperand(&raw mut g, avx_opcode, node, left.base, effect_level))
            && (!g.CanBeBetterLeftOperand(left.base)
                || !X64OperandGenerator::CanBeMemoryOperand(&raw mut g, avx_opcode, node, right.base, effect_level))
        {
            __Cr_swap_T_T_41_4e003::<V<Float>>(&raw mut left, &raw mut right);
        }
        if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, avx_opcode, node, right.base, effect_level) {
            *(inputs as *mut InstructionOperand).add({
                let v_5 = input_count;
                input_count = v_5.wrapping_add(1);
                v_5
            }) = OperandGenerator::UseRegister(&raw mut g.base, left.base);
            let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                &raw mut g,
                right.base,
                inputs as *mut InstructionOperand,
                &raw mut input_count,
                operand_generator_register_use_kind::kUseRegister,
            );
            avx_opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
            sse_opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
            if InstructionSelector::IsTrappingLoad(selector, right.base)
                && InstructionSelector::CanCoverTrappingLoad(selector, node, right.base)
            {
                // In {CanBeMemoryOperand} we have already checked that
                // CanCover(node, right) succeeds, which means that there is no
                // instruction with Effects required_when_unused or
                // produces.control_flow between right and node, and that the node has
                // no other uses. Therefore, we can record the fact that 'right' was
                // embedded in 'node' and we can later delete the Load instruction.
                InstructionSelector::MarkAsTrappingInstruction(selector, node);
                avx_opcode |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
                sse_opcode |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
                InstructionSelector::SetTrappingLoadToRemove(selector, right.base);
                trapping_load = right.base;
            }
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v_6 = input_count;
                input_count = v_6.wrapping_add(1);
                v_6
            }) = OperandGenerator::UseRegister(&raw mut g.base, left.base);
            *(inputs as *mut InstructionOperand).add({
                let v_7 = input_count;
                input_count = v_7.wrapping_add(1);
                v_7
            }) = OperandGenerator::Use(&raw mut g.base, right.base);
        }
    }
    let code: u32 = if InstructionSelector::IsSupported(selector, AVX) { avx_opcode } else { sse_opcode };
    *(&raw mut outputs as *mut InstructionOperand).add(output_count) =
        if InstructionSelector::IsSupported(selector, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
    output_count = output_count.wrapping_add(1);
    let instr = InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
        selector,
        code,
        output_count,
        &raw mut outputs as *mut InstructionOperand,
        input_count,
        inputs as *mut InstructionOperand,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
    if trapping_load.valid() {
        InstructionSelector::UpdateSourcePosition(selector, instr, trapping_load);
    }
}

pub unsafe fn VisitFloatUnop(selector: *mut InstructionSelector, node: OpIndex, input: OpIndex, opcode: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let dst: InstructionOperand = if InstructionSelector::IsSupported(selector, AVX) {
        OperandGenerator::DefineAsRegister(&raw mut g.base, node)
    } else {
        OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
    };
    InstructionSelector::Emit_u32_InstructionOperand_InstructionOperand_usize(
        selector,
        opcode,
        dst,
        OperandGenerator::UseRegister(&raw mut g.base, input),
        0,
        std::ptr::null_mut::<InstructionOperand>(),
    );
}

impl InstructionSelector {
    pub unsafe fn VisitBitcastFloat32ToInt32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64BitcastFI); }

    pub unsafe fn VisitBitcastFloat64ToInt64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64BitcastDL); }

    pub unsafe fn VisitBitcastInt32ToFloat32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64BitcastIF); }

    pub unsafe fn VisitBitcastInt64ToFloat64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64BitcastLD); }

    pub unsafe fn VisitChangeFloat32ToFloat64(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat32ToFloat64);
    }

    pub unsafe fn VisitChangeFloat64ToInt32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEFloat64ToInt32); }

    pub unsafe fn VisitChangeFloat64ToInt64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEFloat64ToInt64); }

    pub unsafe fn VisitChangeFloat64ToUint32(this: *mut Self, node: OpIndex) {
        VisitRO(
            this,
            node,
            kSSEFloat64ToUint32
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(1),
        );
    }

    pub unsafe fn VisitChangeFloat64ToUint64(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat64ToUint64);
    }

    pub unsafe fn VisitChangeInt32ToFloat64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEInt32ToFloat64); }

    pub unsafe fn VisitChangeInt64ToFloat64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEInt64ToFloat64); }

    pub unsafe fn VisitChangeUint32ToFloat64(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEUint32ToFloat64);
    }

    pub unsafe fn VisitFloat32Sqrt(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEFloat32Sqrt); }

    pub unsafe fn VisitFloat64ExtractHighWord32(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat64ExtractHighWord32);
    }

    pub unsafe fn VisitFloat64ExtractLowWord32(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat64ExtractLowWord32);
    }

    pub unsafe fn VisitFloat64Sqrt(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEFloat64Sqrt); }

    pub unsafe fn VisitRoundFloat64ToInt32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEFloat64ToInt32); }

    pub unsafe fn VisitRoundInt32ToFloat32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEInt32ToFloat32); }

    pub unsafe fn VisitRoundInt64ToFloat32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEInt64ToFloat32); }

    pub unsafe fn VisitRoundInt64ToFloat64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kSSEInt64ToFloat64); }

    pub unsafe fn VisitRoundUint32ToFloat32(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEUint32ToFloat32);
    }

    pub unsafe fn VisitRoundUint64ToFloat32(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEUint64ToFloat32);
    }

    pub unsafe fn VisitRoundUint64ToFloat64(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEUint64ToFloat64);
    }

    pub unsafe fn VisitSignExtendWord16ToInt32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Movsxwl); }

    pub unsafe fn VisitSignExtendWord16ToInt64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Movsxwq); }

    pub unsafe fn VisitSignExtendWord8ToInt32(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Movsxbl); }

    pub unsafe fn VisitSignExtendWord8ToInt64(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Movsxbq); }

    pub unsafe fn VisitTruncateFloat32ToInt32(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat32ToInt32);
    }

    pub unsafe fn VisitTruncateFloat32ToUint32(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat32ToUint32);
    }

    pub unsafe fn VisitTruncateFloat64ToFloat32(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat64ToFloat32);
    }

    pub unsafe fn VisitTruncateFloat64ToInt64(this: *mut Self, node: OpIndex) {
        VisitRO(this, node, kSSEFloat64ToInt64);
    }

    pub unsafe fn VisitWord32Clz(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Lzcnt32); }

    pub unsafe fn VisitWord32Ctz(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Tzcnt32); }

    pub unsafe fn VisitWord32Popcnt(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Popcnt32); }

    pub unsafe fn VisitWord64Clz(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Lzcnt); }

    pub unsafe fn VisitWord64Ctz(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Tzcnt); }

    pub unsafe fn VisitWord64Popcnt(this: *mut Self, node: OpIndex) { VisitRO(this, node, kX64Popcnt); }

    pub unsafe fn VisitF16x8Ceil(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F16x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundUp as i32),
        );
    }

    pub unsafe fn VisitF16x8Floor(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F16x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundDown as i32),
        );
    }

    pub unsafe fn VisitF16x8NearestInt(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F16x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToNearest as i32),
        );
    }

    pub unsafe fn VisitF16x8Trunc(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F16x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToZero as i32),
        );
    }

    pub unsafe fn VisitF32x4Ceil(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x4Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundUp as i32),
        );
    }

    pub unsafe fn VisitF32x4Floor(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x4Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundDown as i32),
        );
    }

    pub unsafe fn VisitF32x4NearestInt(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x4Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToNearest as i32),
        );
    }

    pub unsafe fn VisitF32x4Trunc(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x4Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToZero as i32),
        );
    }

    pub unsafe fn VisitF32x8Ceil(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundUp as i32),
        );
    }

    pub unsafe fn VisitF32x8Floor(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundDown as i32),
        );
    }

    pub unsafe fn VisitF32x8NearestInt(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToNearest as i32),
        );
    }

    pub unsafe fn VisitF32x8Trunc(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F32x8Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToZero as i32),
        );
    }

    pub unsafe fn VisitF64x2Ceil(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F64x2Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundUp as i32),
        );
    }

    pub unsafe fn VisitF64x2Floor(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F64x2Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundDown as i32),
        );
    }

    pub unsafe fn VisitF64x2NearestInt(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F64x2Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToNearest as i32),
        );
    }

    pub unsafe fn VisitF64x2Trunc(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kX64F64x2Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToZero as i32),
        );
    }

    pub unsafe fn VisitFloat32RoundDown(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat32Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundDown as i32),
        );
    }

    pub unsafe fn VisitFloat32RoundTiesEven(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat32Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToNearest as i32),
        );
    }

    pub unsafe fn VisitFloat32RoundTruncate(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat32Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToZero as i32),
        );
    }

    pub unsafe fn VisitFloat32RoundUp(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat32Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundUp as i32),
        );
    }

    pub unsafe fn VisitFloat64RoundDown(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat64Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundDown as i32),
        );
    }

    pub unsafe fn VisitFloat64RoundTiesEven(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat64Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToNearest as i32),
        );
    }

    pub unsafe fn VisitFloat64RoundTruncate(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat64Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundToZero as i32),
        );
    }

    pub unsafe fn VisitFloat64RoundUp(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat64Round
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(kRoundUp as i32),
        );
    }

    pub unsafe fn VisitSignExtendWord32ToInt64(this: *mut Self, node: OpIndex) { VisitRR(this, node, kX64Movsxlq); }

    pub unsafe fn VisitTruncateFloat64ToUint32(this: *mut Self, node: OpIndex) {
        VisitRR(
            this,
            node,
            kSSEFloat64ToUint32
                | BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(0),
        );
    }

    pub unsafe fn VisitTruncateFloat64ToWord32(this: *mut Self, node: OpIndex) {
        VisitRR(this, node, kArchTruncateDoubleToI);
    }

    pub unsafe fn VisitTruncateFloat64ToFloat16RawBits(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<ChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] =
            [OperandGenerator::TempDoubleRegister(&raw mut g.base), OperandGenerator::TempRegister(&raw mut g.base)];
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kSSEFloat64ToFloat16RawBits,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(
                &raw mut g.base,
                ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base,
            ),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitChangeFloat16RawBitsToFloat64(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<ChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempDoubleRegister(&raw mut g.base)];
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kSSEFloat16RawBitsToFloat64,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitTruncateInt64ToInt32(this: *mut Self, node: OpIndex) {
        // We rely on the fact that TruncateInt64ToInt32 zero extends the
        // value (see ZeroExtendsWord32ToWord64). So all code paths here
        // have to satisfy that condition.
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<ChangeOp>(V_AnyOrNone::new_OpIndex(node));
        let mut value = ChangeOp::input::<UntaggedUnion<Word, Float>>(op).base;
        let value_op = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_d4c35::<TaggedBitcastOp, { turboshaft_mask_93ab5 }, { OpMaskT_TaggedBitcastOp_190f::turboshaft_value_4ec99 }>(V_AnyOrNone::new_OpIndex(value));
        let can_cover: bool;
        if !value_op.is_null() {
            can_cover =
                Self::CanCover(this, node, value) && Self::CanCover(this, node, TaggedBitcastOp::input(value_op));
            value = TaggedBitcastOp::input(value_op);
        } else {
            can_cover = Self::CanCover(this, node, value);
        }
        if can_cover {
            let value_op = (*this).base.Get(V_AnyOrNone::new_OpIndex(value));
            let mut shift = Operation::turboshaft_TryCast_const_1024_ea395::<
                ShiftOp,
                { turboshaft_mask_4d841 },
                { OpMaskT_ShiftOp_371d::turboshaft_value_ad516 },
            >(value_op);
            if !shift.is_null()
                || !({
                    shift = Operation::turboshaft_TryCast_const_1024_ea395::<
                        ShiftOp,
                        { turboshaft_mask_4d841 },
                        { OpMaskT_ShiftOp_fdb1::turboshaft_value_a59ed },
                    >(value_op);
                    shift
                })
                .is_null()
            {
                if (*this)
                    .base
                    .MatchIntegralWord32Constant(V::<Any>::new_T::<WordWithBits<32>>(ShiftOp::right(shift)), 32)
                {
                    if Self::CanCover(this, value, ShiftOp::left::<Word>(shift).base)
                        && TryEmitLoadForLoadWord64AndShiftRight(this, value, kX64Movl)
                    {
                        // We just defined and emitted a 32-bit Load for {value} (the upper
                        // 32 bits only since it was getting shifted by 32 bits to the right
                        // afterwards); we now define {node} as a rename of {value} without
                        // needing to do a truncation.
                        Self::EmitIdentity(this, node);
                        return;
                    }
                    Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                        this,
                        kX64Shr,
                        OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                        OperandGenerator::UseRegister(&raw mut g.base, ShiftOp::left::<Word>(shift).base),
                        OperandGenerator::TempImmediate(&raw mut g.base, 32),
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                    return;
                }
            }
        }
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64Movl,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::Use(&raw mut g.base, value),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitFloat32Add(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat32Add, kSSEFloat32Add);
    }

    pub unsafe fn VisitFloat32Sub(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat32Sub, kSSEFloat32Sub);
    }

    pub unsafe fn VisitFloat32Mul(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat32Mul, kSSEFloat32Mul);
    }

    pub unsafe fn VisitFloat32Div(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat32Div, kSSEFloat32Div);
    }

    pub unsafe fn VisitFloat32Abs(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<FloatUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(this, node, FloatUnaryOp::input(op).base, kX64Float32Abs);
    }

    pub unsafe fn VisitFloat32Max(this: *mut Self, node: OpIndex) { VisitRRO(this, node, kSSEFloat32Max); }

    pub unsafe fn VisitFloat32Min(this: *mut Self, node: OpIndex) { VisitRRO(this, node, kSSEFloat32Min); }

    pub unsafe fn VisitFloat64Add(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat64Add, kSSEFloat64Add);
    }

    pub unsafe fn VisitFloat64Sub(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat64Sub, kSSEFloat64Sub);
    }

    pub unsafe fn VisitFloat64Mul(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat64Mul, kSSEFloat64Mul);
    }

    pub unsafe fn VisitFloat64Div(this: *mut Self, node: OpIndex) {
        VisitFloatBinop(this, node, kAVXFloat64Div, kSSEFloat64Div);
    }

    pub unsafe fn VisitFloat64Mod(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<FloatBinopOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempRegister_Register(&raw mut g.base, rax)];
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kSSEFloat64Mod,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, FloatBinopOp::left(op).base),
            OperandGenerator::UseRegister(&raw mut g.base, FloatBinopOp::right(op).base),
            1,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitFloat64Max(this: *mut Self, node: OpIndex) { VisitRRO(this, node, kSSEFloat64Max); }

    pub unsafe fn VisitFloat64Min(this: *mut Self, node: OpIndex) { VisitRRO(this, node, kSSEFloat64Min); }

    pub unsafe fn VisitFloat64Abs(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<FloatUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(this, node, FloatUnaryOp::input(op).base, kX64Float64Abs);
    }

    pub unsafe fn VisitFloat64RoundTiesAway(this: *mut Self, node: OpIndex) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitFloat32Neg(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<FloatUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(this, node, FloatUnaryOp::input(op).base, kX64Float32Neg);
    }

    pub unsafe fn VisitFloat64Neg(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<FloatUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(this, node, FloatUnaryOp::input(op).base, kX64Float64Neg);
    }

    /// Visit the node and generate code for IEEE 754 functions.
    pub unsafe fn VisitFloat64Ieee754Binop(this: *mut Self, node: OpIndex, opcode: u32) {
        let op = (*this).base.Cast::<FloatBinopOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        Instruction::MarkAsCall(Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            opcode,
            OperandGenerator::DefineAsFixed_XMMRegister(&raw mut g.base, node, xmm0),
            OperandGenerator::UseFixed_XMMRegister(&raw mut g.base, FloatBinopOp::left(op).base, xmm0),
            OperandGenerator::UseFixed_XMMRegister(&raw mut g.base, FloatBinopOp::right(op).base, xmm1),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        ));
    }

    pub unsafe fn VisitFloat64Ieee754Unop(this: *mut Self, node: OpIndex, opcode: u32) {
        let op = (*this).base.Cast::<FloatUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        Instruction::MarkAsCall(Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            opcode,
            OperandGenerator::DefineAsFixed_XMMRegister(&raw mut g.base, node, xmm0),
            OperandGenerator::UseFixed_XMMRegister(&raw mut g.base, FloatUnaryOp::input(op).base, xmm0),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        ));
    }

    /// Moving floating-point param from GP param register to FPR to participate in
    /// subsequent operations, whether CallCFunction or normal floating-point
    /// operations.
    pub unsafe fn EmitMoveParamToFPR(this: *mut Self, node: OpIndex, index: i32) {}

    pub unsafe fn EmitDecompressTaggedParam(this: *mut Self, node: OpIndex, mut temp_op: InstructionOperand) {
        let mut g = X64OperandGenerator::new(this);
        let mut result_op = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        let opcode: u32 = if op_eq_MaybeRegisterRepresentation(
            (*(*this).base.Cast::<ParameterOp>(V_AnyOrNone::new_OpIndex(node))).rep.base,
            RegisterRepresentation::Compressed().base,
        ) {
            kX64Movl
        } else {
            kX64MovqDecompressTagged
        };
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            1,
            &raw mut result_op,
            1,
            &raw mut temp_op,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    /// In LOONG64, calling convention uses free GP param register to pass
    /// floating-point arguments when no FP param register is available. But
    /// gap does not support moving from FPR to GPR, so we add EmitMoveFPRToParam
    /// to complete movement.
    pub unsafe fn EmitMoveFPRToParam(this: *mut Self, op: *mut InstructionOperand, location: LinkageLocation) {}

    pub unsafe fn EmitPrepareArguments(
        this: *mut Self,
        arguments: *mut ZoneVector<PushParameter>,
        call_descriptor: *const CallDescriptor,
        node: OpIndex,
    ) {
        let mut g = X64OperandGenerator::new(this);
        // Prepare for C function call.
        if CallDescriptor::IsCFunctionCall(call_descriptor) {
            Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                this,
                kArchPrepareCallCFunction
                    | BitField_i32_23_9::base_encode_i32_4bdc3::<
                        { BitField_i32_23_9::base_kMax_140e4 },
                        { base_kShift_ac8b2 },
                    >(CallDescriptor::ParameterCount(call_descriptor) as i32),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            // Poke any stack arguments.
            let mut n: usize = 0;
            while n < ZoneVector::<PushParameter>::size(arguments) {
                let input = *ZoneVector::<PushParameter>::op_index(arguments, n);
                if input.node.valid() {
                    let slot = n as i32;
                    let value: InstructionOperand = if X64OperandGenerator::CanBeImmediate(&raw mut g, input.node) {
                        OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, input.node)
                    } else {
                        OperandGenerator::UseRegister(&raw mut g.base, input.node)
                    };
                    Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                        this,
                        kX64Poke
                            | BitField_i32_23_9::base_encode_i32_4bdc3::<
                                { BitField_i32_23_9::base_kMax_140e4 },
                                { base_kShift_ac8b2 },
                            >(slot),
                        OperandGenerator::NoOutput(&raw mut g.base),
                        value,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                }
                n += 1;
            }
        } else {
            // Push any stack arguments.
            let effect_level = Self::GetEffectLevel(this, node);
            // Since the stack header and local/spill slot sections are separately
            // aligned, the outgoing argument area must consist of an even number of
            // slots to maintain 16-byte alignment. {arguments} has one entry per
            // stack slot, so if it has an odd size we push one extra padding slot
            // first. Like on arm64, the padding thus sits at the highest address,
            // directly above the last argument:
            //
            //   [caller frame / return slots]
            //   padding (Smi zero)      <- only if arguments->size() is odd
            //   argument n-1            <- pushed first among the real arguments
            //   ...
            //   argument 0              <- rsp (16-byte aligned) at the call
            //
            // The callee knows about this slot: CallDescriptor::GetOffsetToReturns()
            // and GetStackParameterDelta() account for it (Linkage), callees compiled
            // by TurboFan drop it in CodeGenerator::AssembleReturn, and the wasm
            // linkage places stack return slots above it. The padding slot is
            // initialized with Smi zero (rather than just reserved with a stack
            // pointer decrement) because it lies within the argument area of the
            // callee and may thus be visited by the GC as a tagged slot.
            //
            // kX64Push accounts for the padding in the code generator's sp_delta
            // bookkeeping like for any other pushed slot, and the call instruction
            // resets sp_delta afterwards.
            //
            // This is a no-op when the flag is off (ShouldPadArguments is false).
            let stack_slot_count = ZoneVector::<PushParameter>::size(arguments) as i32;
            if ShouldPadArguments(stack_slot_count) {
                Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                    this,
                    kX64Push,
                    OperandGenerator::NoOutput(&raw mut g.base),
                    OperandGenerator::UseImmediate(&raw mut g.base, kSystemPointerSize),
                    OperandGenerator::UseImmediate(&raw mut g.base, 0),
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
            }
            let mut stack_decrement: i32 = 0;
            let range_1 = base_Reversed_T_104_4e1c9::<PushParameter>(arguments);
            let mut begin_1 = range_1.base_begin_const_9c209();
            let end_1 = range_1.base_end_const_3780d();
            while __Cr_op_ne_T_T_222_178e3::<PushParameter>(begin_1, end_1) {
                'next: {
                    let input = *begin_1.__Cr_op_deref_const_71233();
                    stack_decrement = stack_decrement.wrapping_add(kSystemPointerSize);
                    // Skip holes in the param array. These represent both extra slots for
                    // multi-slot values and padding slots for alignment.
                    if !input.node.valid() {
                        break 'next;
                    }
                    let decrement = OperandGenerator::UseImmediate(&raw mut g.base, stack_decrement);
                    stack_decrement = 0;
                    if X64OperandGenerator::CanBeImmediate(&raw mut g, input.node) {
                        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                            this,
                            kX64Push,
                            OperandGenerator::NoOutput(&raw mut g.base),
                            decrement,
                            OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, input.node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    } else if Self::IsSupported(this, INTEL_ATOM)
                        || InstructionSequence::IsFP(Self::sequence(this), Self::GetVirtualRegister(this, input.node))
                    {
                        // TODO(titzer): X64Push cannot handle stack->stack double moves
                        // because there is no way to encode fixed double slots.
                        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                            this,
                            kX64Push,
                            OperandGenerator::NoOutput(&raw mut g.base),
                            decrement,
                            OperandGenerator::UseRegister(&raw mut g.base, input.node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    } else if X64OperandGenerator::CanBeMemoryOperand(
                        &raw mut g,
                        kX64Push,
                        node,
                        input.node,
                        effect_level,
                    ) {
                        let mut outputs = rt::room!([InstructionOperand; 1]);
                        rt::construct_array(
                            &raw mut outputs as *mut InstructionOperand,
                            rt::len(&raw const outputs),
                            |e_1| *e_1 = InstructionOperand::new(),
                        );
                        rt::local!(inputs, [InstructionOperand; 5]);
                        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_2| {
                            *e_2 = InstructionOperand::new()
                        });
                        let mut input_count: usize = 0;
                        let v_3 = input_count;
                        input_count = v_3.wrapping_add(1);
                        *(inputs as *mut InstructionOperand).add(v_3) = decrement;
                        let mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
                            &raw mut g,
                            input.node,
                            inputs as *mut InstructionOperand,
                            &raw mut input_count,
                            operand_generator_register_use_kind::kUseRegister,
                        );
                        let opcode = kX64Push | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(mode);
                        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                            this,
                            opcode,
                            0,
                            &raw mut outputs as *mut InstructionOperand,
                            input_count,
                            inputs as *mut InstructionOperand,
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    } else {
                        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                            this,
                            kX64Push,
                            OperandGenerator::NoOutput(&raw mut g.base),
                            decrement,
                            OperandGenerator::UseAny(&raw mut g.base, input.node),
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    }
                }
                reverse_iterator::<*mut PushParameter>::__Cr_op_inc_a5871(&raw mut begin_1);
            }
        }
    }

    pub unsafe fn EmitPrepareResults(
        this: *mut Self,
        results: *mut ZoneVector<PushParameter>,
        call_descriptor: *const CallDescriptor,
        node: OpIndex,
    ) {
        let mut g = X64OperandGenerator::new(this);
        for mut output in
            rt::values(ZoneVector::<PushParameter>::begin(results), ZoneVector::<PushParameter>::end(results))
        {
            if !output.location.IsCallerFrameSlot() {
                if !output.op.IsInvalid() {
                    let mut result_op = OperandGenerator::DefineAsRegister(&raw mut g.base, output.node);
                    let opcode: u32 = if output.needs_decompression { kX64MovqDecompressTagged } else { kX64Movl };
                    Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                        this,
                        opcode,
                        1,
                        &raw mut result_op,
                        1,
                        &raw mut output.op,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                }
                continue;
            }
            // Skip any alignment holes in nodes.
            if output.node.valid() {
                if output.location.GetType().op_eq(MachineType::Float32()) {
                    Self::MarkAsFloat32(this, output.node);
                } else if output.location.GetType().op_eq(MachineType::Float64()) {
                    Self::MarkAsFloat64(this, output.node);
                } else if output.location.GetType().op_eq(MachineType::Simd128()) {
                    Self::MarkAsSimd128(this, output.node);
                }
                let offset = CallDescriptor::GetOffsetToReturns(call_descriptor);
                let reverse_slot = output.location.GetLocation().wrapping_neg().wrapping_sub(offset);
                let mut slot = OperandGenerator::UseImmediate(&raw mut g.base, reverse_slot);
                if CallDescriptor::IsAnyWasmFunctionCall(call_descriptor)
                    && output.location.GetType().op_eq(MachineType::AnyTagged())
                    && Self::IsReallyUsed(this, output.node)
                {
                    let mut temp = OperandGenerator::TempRegister(&raw mut g.base);
                    Self::MarkAsRepresentation_InstructionOperand_ref(
                        this,
                        machine_representation::kTagged,
                        &raw const temp,
                    );
                    Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                        this,
                        kX64Peek,
                        1,
                        &raw mut temp,
                        1,
                        &raw mut slot,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                    let mut result = OperandGenerator::DefineAsRegister(&raw mut g.base, output.node);
                    let opcode: u32 = if output.needs_decompression { kX64MovqDecompressTagged } else { kX64Movl };
                    Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                        this,
                        opcode,
                        1,
                        &raw mut result,
                        1,
                        &raw mut temp,
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                    continue;
                }
                let mut result = OperandGenerator::DefineAsRegister(&raw mut g.base, output.node);
                Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
                    this,
                    kX64Peek,
                    1,
                    &raw mut result,
                    1,
                    &raw mut slot,
                    0,
                    std::ptr::null_mut::<InstructionOperand>(),
                );
            }
        }
    }

    pub unsafe fn IsTailCallAddressImmediate(this: *mut Self) -> bool { true }
}

pub unsafe fn VisitCompareWithMemoryOperand(
    selector: *mut InstructionSelector,
    mut opcode: u32,
    left: OpIndex,
    right: InstructionOperand,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let mut input_count: usize = 0;
    rt::local!(inputs, [InstructionOperand; 6]);
    rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_1| *e_1 = InstructionOperand::new());
    let addressing_mode = X64OperandGenerator::GetEffectiveAddressMemoryOperand(
        &raw mut g,
        left,
        inputs as *mut InstructionOperand,
        &raw mut input_count,
        operand_generator_register_use_kind::kUseRegister,
    );
    opcode |= AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode);
    let v_2 = input_count;
    input_count = v_2.wrapping_add(1);
    *(inputs as *mut InstructionOperand).add(v_2) = right;
    if FlagsContinuation::IsSelect(cont) {
        if opcode == kUnorderedEqual as u32 {
            FlagsContinuation::Negate(cont);
            *(inputs as *mut InstructionOperand).add({
                let v_3 = input_count;
                input_count = v_3.wrapping_add(1);
                v_3
            }) = OperandGenerator::UseRegister(&raw mut g.base, FlagsContinuation::true_value(cont));
            *(inputs as *mut InstructionOperand).add({
                let v_4 = input_count;
                input_count = v_4.wrapping_add(1);
                v_4
            }) = OperandGenerator::Use(&raw mut g.base, FlagsContinuation::false_value(cont));
        } else {
            *(inputs as *mut InstructionOperand).add({
                let v_5 = input_count;
                input_count = v_5.wrapping_add(1);
                v_5
            }) = OperandGenerator::UseRegister(&raw mut g.base, FlagsContinuation::false_value(cont));
            *(inputs as *mut InstructionOperand).add({
                let v_6 = input_count;
                input_count = v_6.wrapping_add(1);
                v_6
            }) = OperandGenerator::Use(&raw mut g.base, FlagsContinuation::true_value(cont));
        }
    }
    InstructionSelector::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
        selector,
        opcode,
        0,
        std::ptr::null_mut::<InstructionOperand>(),
        input_count,
        inputs as *mut InstructionOperand,
        cont,
    );
}

/// Shared routine for multiple compare operations.
pub unsafe fn VisitCompare(
    selector: *mut InstructionSelector,
    opcode: u32,
    left: InstructionOperand,
    right: InstructionOperand,
    cont: *mut FlagsContinuation,
) {
    if FlagsContinuation::IsSelect(cont) {
        let mut g = X64OperandGenerator::new(selector);
        let mut inputs: [InstructionOperand; 4] = [left, right, InstructionOperand::new(), InstructionOperand::new()];
        if FlagsContinuation::condition(cont) == kUnorderedEqual {
            FlagsContinuation::Negate(cont);
            inputs[2] = OperandGenerator::UseRegister(&raw mut g.base, FlagsContinuation::true_value(cont));
            inputs[3] = OperandGenerator::Use(&raw mut g.base, FlagsContinuation::false_value(cont));
        } else {
            inputs[2] = OperandGenerator::UseRegister(&raw mut g.base, FlagsContinuation::false_value(cont));
            inputs[3] = OperandGenerator::Use(&raw mut g.base, FlagsContinuation::true_value(cont));
        }
        InstructionSelector::compiler_EmitWithContinuation_u32_usize_InstructionOperand_ptr_usize_Instruct_0803d(
            selector,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            4,
            &raw mut inputs as *mut InstructionOperand,
            cont,
        );
        return;
    }
    InstructionSelector::EmitWithContinuation_u32_InstructionOperand_InstructionOperand_Flags(
        selector, opcode, left, right, cont,
    );
}

/// Shared routine for multiple compare operations.
pub unsafe fn VisitCompare_OpIndex(
    selector: *mut InstructionSelector,
    opcode: u32,
    mut left: OpIndex,
    mut right: OpIndex,
    cont: *mut FlagsContinuation,
    commutative: bool,
) {
    let mut g = X64OperandGenerator::new(selector);
    if commutative && g.CanBeBetterLeftOperand(right) {
        __Cr_swap_T_T_41_4e003::<OpIndex>(&raw mut left, &raw mut right);
    }
    VisitCompare(
        selector,
        opcode,
        OperandGenerator::UseRegister(&raw mut g.base, left),
        OperandGenerator::Use(&raw mut g.base, right),
        cont,
    );
}

pub unsafe fn MachineTypeForNarrow(
    selector: *mut InstructionSelector,
    node: OpIndex,
    hint_node: OpIndex,
) -> MachineType {
    if InstructionSelector::IsLoadOrLoadImmutable(selector, hint_node) {
        let hint = InstructionSelector_LoadView::loaded_rep(&InstructionSelector::load_view(selector, hint_node));
        let mut constant: isize = 0;
        if (*selector).base.MatchSignedIntegralConstant(V::<Any>::new_OpIndex(node), &raw mut constant) {
            if hint.op_eq(MachineType::Int8()) {
                if constant >= i8::MIN as isize && constant <= i8::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Uint8()) {
                if constant >= u8::MIN as isize && constant <= u8::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Int16()) {
                if constant >= i16::MIN as isize && constant <= i16::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Uint16()) {
                if constant >= u16::MIN as isize && constant <= u16::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Int32()) {
                if constant >= i32::MIN as isize && constant <= i32::MAX as isize {
                    return hint;
                }
            } else if hint.op_eq(MachineType::Uint32()) {
                if constant >= u32::MIN as isize && constant <= u32::MAX as isize {
                    return hint;
                }
            }
        }
    }
    if InstructionSelector::IsLoadOrLoadImmutable(selector, node) {
        return InstructionSelector_LoadView::loaded_rep(&InstructionSelector::load_view(selector, node));
    }
    MachineType::None_()
}

pub unsafe fn IsIntConstant(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    let constant = Operation::turboshaft_TryCast_const_1024_c504d::<ConstantOp, { opcode_ }>(
        (*selector).base.Get(V_AnyOrNone::new_OpIndex(node)),
    );
    if !constant.is_null() {
        return (*constant).kind == constant_op_kind::kWord32 || (*constant).kind == constant_op_kind::kWord64;
    }
    false
}

pub unsafe fn IsWordAnd(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
        WordBinopOp,
        { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
    >((*selector).base.Get(V_AnyOrNone::new_OpIndex(node)));
    if !binop.is_null() {
        return (*binop).kind == word_binop_op_kind::kBitwiseAnd;
    }
    false
}

/// The result of WordAnd with a positive interger constant in X64 is known to
/// be sign(zero)-extended. Comparing this result with another positive interger
/// constant can have narrowed operand.
pub unsafe fn MachineTypeForNarrowWordAnd(
    selector: *mut InstructionSelector,
    and_node: OpIndex,
    constant_node: OpIndex,
) -> MachineType {
    let op = (*selector).base.Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(and_node));
    let and_left = WordBinopOp::left_Word(op);
    let and_right = WordBinopOp::right_Word(op);
    let and_constant_node: OpIndex = if IsIntConstant(selector, and_right.base) {
        and_right.base
    } else if IsIntConstant(selector, and_left.base) {
        and_left.base
    } else {
        OpIndex::new()
    };
    if and_constant_node.valid() {
        let mut and_constant: isize = 0;
        let mut cmp_constant: isize = 0;
        (*selector).base.MatchSignedIntegralConstant(V::<Any>::new_OpIndex(and_constant_node), &raw mut and_constant);
        (*selector).base.MatchSignedIntegralConstant(V::<Any>::new_OpIndex(constant_node), &raw mut cmp_constant);
        if and_constant >= 0 && cmp_constant >= 0 {
            let constant: isize = if and_constant > cmp_constant { and_constant } else { cmp_constant };
            if constant <= i8::MAX as isize {
                return MachineType::Int8();
            } else if constant <= u8::MAX as isize {
                return MachineType::Uint8();
            } else if constant <= i16::MAX as isize {
                return MachineType::Int16();
            } else if constant <= u16::MAX as isize {
                return MachineType::Uint16();
            } else if constant <= i32::MAX as isize {
                return MachineType::Int32();
            } else if constant <= u32::MAX as isize {
                return MachineType::Uint32();
            }
        }
    }
    MachineType::None_()
}

/// Tries to match the size of the given opcode to that of the operands, if
/// possible.
pub unsafe fn TryNarrowOpcodeSize(
    selector: *mut InstructionSelector,
    opcode: u32,
    left: OpIndex,
    right: OpIndex,
    cont: *mut FlagsContinuation,
) -> u32 {
    let left_type: MachineType;
    let right_type: MachineType;
    if IsWordAnd(selector, left) && IsIntConstant(selector, right) {
        left_type = MachineTypeForNarrowWordAnd(selector, left, right);
        right_type = left_type;
    } else if IsWordAnd(selector, right) && IsIntConstant(selector, left) {
        right_type = MachineTypeForNarrowWordAnd(selector, right, left);
        left_type = right_type;
    } else {
        // TODO(epertoso): we can probably get some size information out phi nodes.
        // If the load representations don't match, both operands will be
        // zero/sign-extended to 32bit.
        left_type = MachineTypeForNarrow(selector, left, right);
        right_type = MachineTypeForNarrow(selector, right, left);
    }
    if left_type.op_eq(right_type) {
        match left_type.representation() {
            machine_representation::kBit | machine_representation::kWord8 => {
                if opcode == kX64Test || opcode == kX64Test32 {
                    return kX64Test8;
                }
                if opcode == kX64Cmp || opcode == kX64Cmp32 {
                    if left_type.semantic() == machine_semantic::kUint32 {
                        FlagsContinuation::OverwriteUnsignedIfSigned(cont);
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_b1995(machine_semantic::kInt32, left_type.semantic());
                        rt::check!(_cmp, V8_Fatal, c"MachineSemantic::kInt32 == left_type.semantic()");
                    }
                    return kX64Cmp8;
                }
            }
            // Cmp16/Test16 may introduce LCP(Length-Changing-Prefixes) stall, use
            // Cmp32/Test32 instead.
            // Fall through.
            machine_representation::kWord16 | machine_representation::kWord32 => {
                if opcode == kX64Test {
                    return kX64Test32;
                }
                if opcode == kX64Cmp {
                    if left_type.semantic() == machine_semantic::kUint32 {
                        FlagsContinuation::OverwriteUnsignedIfSigned(cont);
                    } else {
                        let _cmp = base_CmpEQImpl_T_T_424_b1995(machine_semantic::kInt32, left_type.semantic());
                        rt::check!(_cmp, V8_Fatal, c"MachineSemantic::kInt32 == left_type.semantic()");
                    }
                    return kX64Cmp32;
                }
            }
            machine_representation::kTaggedSigned
            | machine_representation::kTaggedPointer
            | machine_representation::kTagged => {
                // When pointer compression is enabled the lower 32-bits uniquely
                // identify tagged value.
                if opcode == kX64Cmp {
                    return kX64Cmp32;
                }
            }
            _ => {}
        }
    }
    opcode
}

/// Remove unnecessary WordAnd
/// For example:
/// 33:  IfFalse(31)
/// 517: Int32Constant[65535]
/// 518: Word32And(18, 517)
/// 36:  Int32Constant[266]
/// 37:  Int32LessThanOrEqual(36, 518)
/// 38:  Branch[None]
///
/// If Int32LessThanOrEqual select cmp16, the above Word32And can be removed:
/// 33:  IfFalse(31)
/// 36:  Int32Constant[266]
/// 37:  Int32LessThanOrEqual(36, 18)
/// 38:  Branch[None]
pub unsafe fn RemoveUnnecessaryWordAnd(selector: *mut InstructionSelector, opcode: u32, and_node: OpIndex) -> OpIndex {
    let mask: isize = if opcode == kX64Cmp32 || opcode == kX64Test32 {
        u32::MAX as isize
    } else if opcode == kX64Cmp16 || opcode == kX64Test16 {
        u16::MAX as isize
    } else if opcode == kX64Cmp8 || opcode == kX64Test8 {
        u8::MAX as isize
    } else {
        return and_node;
    };
    let op = (*selector).base.Cast::<WordBinopOp>(V_AnyOrNone::new_OpIndex(and_node));
    let and_left = WordBinopOp::left_Word(op);
    let and_right = WordBinopOp::right_Word(op);
    let mut and_constant_node = OpIndex::new();
    let mut and_other_node = OpIndex::new();
    if IsIntConstant(selector, and_left.base) {
        and_constant_node = and_left.base;
        and_other_node = and_right.base;
    } else if IsIntConstant(selector, and_right.base) {
        and_constant_node = and_right.base;
        and_other_node = and_left.base;
    }
    if and_constant_node.valid() {
        let mut and_constant: isize = 0;
        (*selector).base.MatchSignedIntegralConstant(V::<Any>::new_OpIndex(and_constant_node), &raw mut and_constant);
        if and_constant == mask {
            return and_other_node;
        }
    }
    and_node
}

/// Shared routine for multiple word compare operations.
pub unsafe fn VisitWordCompare(
    selector: *mut InstructionSelector,
    node: OpIndex,
    mut opcode: u32,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    let mut left = Operation::input(op, 0);
    let mut right = Operation::input(op, 1);
    // The 32-bit comparisons automatically truncate Word64
    // values to Word32 range, no need to do that explicitly.
    if opcode == kX64Cmp32 || opcode == kX64Test32 {
        let mut left64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::MatchTruncateWord64ToWord32(
            selector as *const OperationMatcher,
            V::<Any>::new_OpIndex(left),
            ValueMatch_Word64_1::new(&raw mut left64),
        ) {
            left = left64.base;
        }
        let mut right64 = V::<WordWithBits<64>>::new();
        if OperationMatcher::MatchTruncateWord64ToWord32(
            selector as *const OperationMatcher,
            V::<Any>::new_OpIndex(right),
            ValueMatch_Word64_1::new(&raw mut right64),
        ) {
            right = right64.base;
        }
    }
    opcode = TryNarrowOpcodeSize(selector, opcode, left, right, cont);
    // If one of the two inputs is an immediate, make sure it's on the right, or
    // if one of the two inputs is a memory operand, make sure it's on the left.
    let effect_level = InstructionSelector::GetEffectLevel_FlagsContinuation_ptr(selector, node, cont);
    if (!X64OperandGenerator::CanBeImmediate(&raw mut g, right)
        && X64OperandGenerator::CanBeImmediate(&raw mut g, left))
        || (X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, right, effect_level)
            && !X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, left, effect_level))
    {
        if !InstructionSelector::IsCommutative(selector, node) {
            FlagsContinuation::Commute(cont);
        }
        __Cr_swap_T_T_41_4e003::<OpIndex>(&raw mut left, &raw mut right);
    }
    if IsWordAnd(selector, left) {
        left = RemoveUnnecessaryWordAnd(selector, opcode, left);
    }
    // Match immediates on right side of comparison.
    if X64OperandGenerator::CanBeImmediate(&raw mut g, right) {
        if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, left, effect_level) {
            VisitCompareWithMemoryOperand(
                selector,
                opcode,
                left,
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right),
                cont,
            );
            return;
        }
        VisitCompare(
            selector,
            opcode,
            OperandGenerator::Use(&raw mut g.base, left),
            OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, right),
            cont,
        );
        return;
    }
    // Match memory operands on left side of comparison.
    if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, node, left, effect_level) {
        VisitCompareWithMemoryOperand(
            selector,
            opcode,
            left,
            OperandGenerator::UseRegister(&raw mut g.base, right),
            cont,
        );
        return;
    }
    VisitCompare_OpIndex(selector, opcode, left, right, cont, InstructionSelector::IsCommutative(selector, node));
}

pub unsafe fn VisitWord64EqualImpl(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    if !InstructionSelector::isolate(selector).is_null() {
        let mut g = X64OperandGenerator::new(selector);
        let roots_table = Isolate::roots_table(InstructionSelector::isolate(selector)) as *const RootsTable;
        let mut root_index: RootIndex = 0;
        let equal = Operation::Cast_const::<ComparisonOp>((*selector).base.Get(V_AnyOrNone::new_OpIndex(node)));
        let mut object = Handle::<HeapObject>::new();
        if op_eq_MaybeRegisterRepresentation((*equal).rep.base, RegisterRepresentation::Tagged().base)
            && (*selector).base.MatchHeapConstant(ComparisonOp::right::<Any>(equal), &raw mut object)
        {
            if RootsTable::IsRootHandle_HeapObject(roots_table, object, &raw mut root_index) {
                let opcode = kX64Cmp | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(kMode_Root);
                VisitCompare(
                    selector,
                    opcode,
                    OperandGenerator::TempImmediate(
                        &raw mut g.base,
                        MacroAssemblerBase::RootRegisterOffsetForRootIndex(root_index),
                    ),
                    OperandGenerator::UseRegister(&raw mut g.base, ComparisonOp::left::<Any>(equal).base),
                    cont,
                );
                return;
            }
        }
    }
    VisitWordCompare(selector, node, kX64Cmp, cont);
}

pub unsafe fn MatchHeapObjectEqual(
    selector: *mut InstructionSelector,
    node: OpIndex,
    left: *mut OpIndex,
    right: *mut Handle<HeapObject>,
) -> bool {
    let equal = (*selector).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
    if (*selector).base.MatchHeapConstant(ComparisonOp::right::<Any>(equal), right) {
        *left = ComparisonOp::left::<Any>(equal).base;
        return true;
    }
    false
}

pub unsafe fn VisitWord32EqualImpl(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    if !InstructionSelector::isolate(selector).is_null() {
        let mut g = X64OperandGenerator::new(selector);
        let roots_table = Isolate::roots_table(InstructionSelector::isolate(selector)) as *const RootsTable;
        let mut root_index: RootIndex = 0;
        let mut left = OpIndex::new();
        let mut right = Handle::<HeapObject>::new();
        // HeapConstants and CompressedHeapConstants can be treated the same when
        // using them as an input to a 32-bit comparison. Check whether either is
        // present.
        if MatchHeapObjectEqual(selector, node, &raw mut left, &raw mut right) {
            if RootsTable::IsRootHandle_HeapObject(roots_table, right, &raw mut root_index) {
                if RootsTable::IsReadOnly(root_index) {
                    VisitCompare(
                        selector,
                        kX64Cmp32,
                        OperandGenerator::UseRegister(&raw mut g.base, left),
                        OperandGenerator::TempImmediate(
                            &raw mut g.base,
                            MacroAssemblerBase::ReadOnlyRootPtr_Isolate_ptr(
                                root_index,
                                InstructionSelector::isolate(selector),
                            ) as i32,
                        ),
                        cont,
                    );
                    return;
                }
                let opcode = kX64Cmp32 | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(kMode_Root);
                VisitCompare(
                    selector,
                    opcode,
                    OperandGenerator::TempImmediate(
                        &raw mut g.base,
                        MacroAssemblerBase::RootRegisterOffsetForRootIndex(root_index),
                    ),
                    OperandGenerator::UseRegister(&raw mut g.base, left),
                    cont,
                );
                return;
            }
        }
    }
    VisitWordCompare(selector, node, kX64Cmp32, cont);
}

pub unsafe fn VisitCompareZero(
    selector: *mut InstructionSelector,
    user: OpIndex,
    node: OpIndex,
    mut opcode: u32,
    cont: *mut FlagsContinuation,
) {
    let mut g = X64OperandGenerator::new(selector);
    let op = Graph::Get(InstructionSelector::turboshaft_graph(selector), node) as *const Operation;
    if FlagsContinuation::IsBranch(cont)
        && (FlagsContinuation::condition(cont) == kNotEqual || FlagsContinuation::condition(cont) == kEqual)
    {
        let binop = Operation::turboshaft_TryCast_const_1024_c504d::<
            WordBinopOp,
            { OperationT::<WordBinopOp>::turboshaft_opcode_1c39e },
        >(op);
        if !binop.is_null() {
            if InstructionSelector::IsOnlyUserOfNodeInSameBlock(selector, user, node) {
                let is64 =
                    op_eq_MaybeRegisterRepresentation((*binop).rep.base.base, WordRepresentation::Word64().base.base);
                match (*binop).kind {
                    word_binop_op_kind::kAdd => {
                        VisitBinop_FlagsContinuation_ptr(selector, node, if is64 { kX64Add } else { kX64Add32 }, cont);
                        return;
                    }
                    word_binop_op_kind::kSub => {
                        VisitBinop_FlagsContinuation_ptr(selector, node, if is64 { kX64Sub } else { kX64Sub32 }, cont);
                        return;
                    }
                    word_binop_op_kind::kBitwiseAnd => {
                        VisitBinop_FlagsContinuation_ptr(selector, node, if is64 { kX64And } else { kX64And32 }, cont);
                        return;
                    }
                    word_binop_op_kind::kBitwiseOr => {
                        VisitBinop_FlagsContinuation_ptr(selector, node, if is64 { kX64Or } else { kX64Or32 }, cont);
                        return;
                    }
                    _ => {}
                }
            }
        } else {
            let shift = Operation::turboshaft_TryCast_const_1024_c504d::<
                ShiftOp,
                { OperationT::<ShiftOp>::turboshaft_opcode_9d4c2 },
            >(op);
            if !shift.is_null() {
                if InstructionSelector::IsOnlyUserOfNodeInSameBlock(selector, user, node) {
                    let is64 = op_eq_MaybeRegisterRepresentation(
                        (*shift).rep.base.base,
                        WordRepresentation::Word64().base.base,
                    );
                    match (*shift).kind {
                        shift_op_kind::kShiftLeft => {
                            if TryVisitWordShift(
                                selector,
                                node,
                                if is64 { 64 } else { 32 },
                                if is64 { kX64Shl } else { kX64Shl32 },
                                cont,
                            ) {
                                return;
                            }
                        }
                        shift_op_kind::kShiftRightLogical => {
                            if TryVisitWordShift(
                                selector,
                                node,
                                if is64 { 64 } else { 32 },
                                if is64 { kX64Shr } else { kX64Shr32 },
                                cont,
                            ) {
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    let effect_level = InstructionSelector::GetEffectLevel_FlagsContinuation_ptr(selector, node, cont);
    let load =
        Operation::turboshaft_TryCast_const_1024_c504d::<LoadOp, { OperationT::<LoadOp>::turboshaft_opcode_52898 }>(op);
    if !load.is_null() {
        if op_eq((*load).loaded_rep, MemoryRepresentation::Int8())
            || op_eq((*load).loaded_rep, MemoryRepresentation::Uint8())
        {
            if opcode == kX64Cmp32 {
                opcode = kX64Cmp8;
            } else if opcode == kX64Test32 {
                opcode = kX64Test8;
            }
        } else if op_eq((*load).loaded_rep, MemoryRepresentation::Int16())
            || op_eq((*load).loaded_rep, MemoryRepresentation::Uint16())
        {
            if opcode == kX64Cmp32 {
                opcode = kX64Cmp16;
            } else if opcode == kX64Test32 {
                opcode = kX64Test16;
            }
        }
    }
    if X64OperandGenerator::CanBeMemoryOperand(&raw mut g, opcode, user, node, effect_level) {
        VisitCompareWithMemoryOperand(
            selector,
            opcode,
            node,
            OperandGenerator::TempImmediate(&raw mut g.base, 0),
            cont,
        );
    } else {
        VisitCompare(
            selector,
            opcode,
            OperandGenerator::Use(&raw mut g.base, node),
            OperandGenerator::TempImmediate(&raw mut g.base, 0),
            cont,
        );
    }
}

/// Shared routine for multiple float32 compare operations (inputs commuted).
pub unsafe fn VisitFloat32Compare(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    let op = (*selector).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
    let opcode: u32 = if InstructionSelector::IsSupported(selector, AVX) { kAVXFloat32Cmp } else { kSSEFloat32Cmp };
    VisitCompare_OpIndex(
        selector,
        opcode,
        ComparisonOp::right::<Any>(op).base,
        ComparisonOp::left::<Any>(op).base,
        cont,
        false,
    );
}

/// Shared routine for multiple float64 compare operations (inputs commuted).
pub unsafe fn VisitFloat64Compare(selector: *mut InstructionSelector, node: OpIndex, cont: *mut FlagsContinuation) {
    let op = (*selector).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
    let opcode: u32 = if InstructionSelector::IsSupported(selector, AVX) { kAVXFloat64Cmp } else { kSSEFloat64Cmp };
    VisitCompare_OpIndex(
        selector,
        opcode,
        ComparisonOp::right::<Any>(op).base,
        ComparisonOp::left::<Any>(op).base,
        cont,
        false,
    );
}

/// Shared routine for Word32/Word64 Atomic Binops
pub unsafe fn VisitAtomicBinop(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
    let mut g = X64OperandGenerator::new(selector);
    let mut addressing_mode: AddressingMode = 0;
    let mut inputs: [InstructionOperand; 3] = [
        OperandGenerator::UseUniqueRegister(&raw mut g.base, AtomicRMWOp::value(atomic_op)),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, AtomicRMWOp::base(atomic_op).base),
        X64OperandGenerator::GetEffectiveIndexOperand(
            &raw mut g,
            AtomicRMWOp::index(atomic_op).base,
            &raw mut addressing_mode,
        ),
    ];
    let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineAsFixed(&raw mut g.base, node, rax)];
    let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempRegister(&raw mut g.base)];
    let mut code = opcode
        | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode)
        | AtomicWidthField::base_encode_T_645d9::<{ base_kShift_39a91 }>(width);
    if access_kind == memory_access_kind::kTrapping {
        code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
    }
    InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
        selector,
        code,
        rt::len(&raw const outputs),
        &raw mut outputs as *mut InstructionOperand,
        rt::len(&raw const inputs),
        &raw mut inputs as *mut InstructionOperand,
        rt::len(&raw const temps),
        &raw mut temps as *mut InstructionOperand,
    );
}

/// Shared routine for Word32/Word64 Atomic CmpExchg
pub unsafe fn VisitAtomicCompareExchange(
    selector: *mut InstructionSelector,
    node: OpIndex,
    opcode: ArchOpcode,
    width: AtomicWidth,
    access_kind: MemoryAccessKind,
) {
    let atomic_op = (*selector).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
    let mut g = X64OperandGenerator::new(selector);
    let mut addressing_mode: AddressingMode = 0;
    let mut inputs: [InstructionOperand; 4] = [
        OperandGenerator::UseFixed(&raw mut g.base, AtomicRMWOp::expected(atomic_op).value(), rax),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, AtomicRMWOp::value(atomic_op)),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, AtomicRMWOp::base(atomic_op).base),
        X64OperandGenerator::GetEffectiveIndexOperand(
            &raw mut g,
            AtomicRMWOp::index(atomic_op).base,
            &raw mut addressing_mode,
        ),
    ];
    rt::local!(temps, base_SmallVector_fb147<InstructionOperand, 3>);
    <base_SmallVector_fb147<InstructionOperand, 3>>::ctor::<{ base_kInlineSize_c63ae }>(temps);
    let _temps = rt::guard(temps);
    if opcode == kAtomicCompareExchangeWithWriteBarrier {
        <base_SmallVector_fb147<InstructionOperand, 3>>::base_push_back_T_935c9(
            temps,
            OperandGenerator::TempRegister(&raw mut g.base),
        );
        <base_SmallVector_fb147<InstructionOperand, 3>>::base_push_back_T_935c9(
            temps,
            OperandGenerator::TempRegister(&raw mut g.base),
        );
        <base_SmallVector_fb147<InstructionOperand, 3>>::base_push_back_T_935c9(
            temps,
            OperandGenerator::TempRegister(&raw mut g.base),
        );
    }
    let mut outputs: [InstructionOperand; 1] = [OperandGenerator::DefineAsFixed(&raw mut g.base, node, rax)];
    let mut code = opcode
        | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(addressing_mode)
        | AtomicWidthField::base_encode_T_645d9::<{ base_kShift_39a91 }>(width);
    if access_kind == memory_access_kind::kTrapping {
        code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
    }
    InstructionSelector::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
        selector,
        code,
        rt::len(&raw const outputs),
        &raw mut outputs as *mut InstructionOperand,
        rt::len(&raw const inputs),
        &raw mut inputs as *mut InstructionOperand,
        <base_SmallVector_fb147<InstructionOperand, 3>>::size(temps),
        <base_SmallVector_fb147<InstructionOperand, 3>>::data(temps),
    );
}

impl InstructionSelector {
    /// Shared routine for word comparison against zero.
    pub unsafe fn VisitWordCompareZero(
        this: *mut Self,
        mut user: OpIndex,
        mut value: OpIndex,
        cont: *mut FlagsContinuation,
    ) {
        // Try to combine with comparisons against 0 by simply inverting the branch.
        Self::ConsumeEqualZero(this, &raw mut user, &raw mut value, cont);
        if Self::CanCover(this, user, value) {
            let value_op = (*this).base.Get(V_AnyOrNone::new_OpIndex(value));
            let comparison = Operation::turboshaft_TryCast_const_1024_c504d::<
                ComparisonOp,
                { OperationT::<ComparisonOp>::turboshaft_opcode_3c93f },
            >(value_op);
            if !comparison.is_null() {
                if (*comparison).kind == comparison_op_kind::kEqual {
                    match (*comparison).rep.MapTaggedToWord().value() {
                        0 => {
                            FlagsContinuation::OverwriteAndNegateIfEqual(cont, kEqual);
                            VisitWord32EqualImpl(this, value, cont);
                            return;
                        }
                        1 => {
                            FlagsContinuation::OverwriteAndNegateIfEqual(cont, kEqual);
                            if (*this).base.MatchIntegralZero(ComparisonOp::right::<Any>(comparison)) {
                                // Try to combine the branch with a comparison.
                                if Self::CanCover(this, value, ComparisonOp::left::<Any>(comparison).base) {
                                    let left_op = (*this)
                                        .base
                                        .Get(V_AnyOrNone::new_T::<Any>(ComparisonOp::left::<Any>(comparison)));
                                    if Operation::turboshaft_Is_const_1005_782df::<
                                        { turboshaft_mask_4d841 },
                                        { OpMaskT_WordBinopOp_9473::turboshaft_value_b3bd4 },
                                    >(left_op)
                                    {
                                        VisitWordCompare(
                                            this,
                                            ComparisonOp::left::<Any>(comparison).base,
                                            kX64Cmp,
                                            cont,
                                        );
                                        return;
                                    } else if Operation::turboshaft_Is_const_1005_782df::<
                                        { turboshaft_mask_4d841 },
                                        { OpMaskT_WordBinopOp_9616::turboshaft_value_5463a },
                                    >(left_op)
                                    {
                                        VisitWordCompare(
                                            this,
                                            ComparisonOp::left::<Any>(comparison).base,
                                            kX64Test,
                                            cont,
                                        );
                                        return;
                                    }
                                }
                                VisitCompareZero(
                                    this,
                                    value,
                                    ComparisonOp::left::<Any>(comparison).base,
                                    kX64Cmp,
                                    cont,
                                );
                                return;
                            }
                            VisitWord64EqualImpl(this, value, cont);
                            return;
                        }
                        2 => {
                            FlagsContinuation::OverwriteAndNegateIfEqual(cont, kUnorderedEqual);
                            VisitFloat32Compare(this, value, cont);
                            return;
                        }
                        3 => {
                            let is_self_compare = ComparisonOp::left::<Any>(comparison)
                                .base
                                .op_eq(ComparisonOp::right::<Any>(comparison).base);
                            FlagsContinuation::OverwriteAndNegateIfEqual(
                                cont,
                                if is_self_compare { kIsNotNaN } else { kUnorderedEqual },
                            );
                            VisitFloat64Compare(this, value, cont);
                            return;
                        }
                        _ => {}
                    }
                } else {
                    match (*comparison).rep.MapTaggedToWord().value() {
                        0 => {
                            FlagsContinuation::OverwriteAndNegateIfEqual(
                                cont,
                                Self::GetComparisonFlagCondition(this, comparison),
                            );
                            VisitWordCompare(this, value, kX64Cmp32, cont);
                            return;
                        }
                        1 => {
                            FlagsContinuation::OverwriteAndNegateIfEqual(
                                cont,
                                Self::GetComparisonFlagCondition(this, comparison),
                            );
                            VisitWordCompare(this, value, kX64Cmp, cont);
                            return;
                        }
                        2 => {
                            if (*comparison).kind == comparison_op_kind::kSignedLessThan {
                                FlagsContinuation::OverwriteAndNegateIfEqual(cont, kUnsignedGreaterThan);
                                VisitFloat32Compare(this, value, cont);
                                return;
                            } else {
                                FlagsContinuation::OverwriteAndNegateIfEqual(cont, kUnsignedGreaterThanOrEqual);
                                VisitFloat32Compare(this, value, cont);
                                return;
                            }
                        }
                        3 => {
                            if (*comparison).kind == comparison_op_kind::kSignedLessThan {
                                if (*this).base.MatchZero(ComparisonOp::left::<Any>(comparison)) {
                                    let right = (*this)
                                        .base
                                        .Get(V_AnyOrNone::new_T::<Any>(ComparisonOp::right::<Any>(comparison)));
                                    if Operation::turboshaft_Is_const_1005_782df::<
                                        { turboshaft_mask_4d841 },
                                        { OpMaskT_FloatUnaryOp_bdfe::turboshaft_value_0bd0d },
                                    >(right)
                                    {
                                        // This matches the pattern
                                        //
                                        //   Float64LessThan(#0.0, Float64Abs(x))
                                        //
                                        // which TurboFan generates for NumberToBoolean in the general
                                        // case, and which evaluates to false if x is 0, -0 or NaN. We
                                        // can compile this to a simple (v)ucomisd using not_equal
                                        // flags condition, which avoids the costly Float64Abs.
                                        FlagsContinuation::OverwriteAndNegateIfEqual(cont, kNotEqual);
                                        let opcode: u32 =
                                            if Self::IsSupported(this, AVX) { kAVXFloat64Cmp } else { kSSEFloat64Cmp };
                                        VisitCompare_OpIndex(
                                            this,
                                            opcode,
                                            ComparisonOp::left::<Any>(comparison).base,
                                            FloatUnaryOp::input(Operation::Cast_const::<FloatUnaryOp>(right)).base,
                                            cont,
                                            false,
                                        );
                                        return;
                                    }
                                }
                                FlagsContinuation::OverwriteAndNegateIfEqual(cont, kUnsignedGreaterThan);
                                VisitFloat64Compare(this, value, cont);
                                return;
                            } else {
                                FlagsContinuation::OverwriteAndNegateIfEqual(cont, kUnsignedGreaterThanOrEqual);
                                VisitFloat64Compare(this, value, cont);
                                return;
                            }
                        }
                        _ => {}
                    }
                }
            } else if Operation::turboshaft_Is_const_1005_782df::<
                { turboshaft_mask_4d841 },
                { OpMaskT_WordBinopOp_37fe::turboshaft_value_125d4 },
            >(value_op)
            {
                VisitWordCompare(this, value, kX64Cmp32, cont);
                return;
            } else if Operation::turboshaft_Is_const_1005_782df::<
                { turboshaft_mask_4d841 },
                { OpMaskT_WordBinopOp_ea70::turboshaft_value_4e65f },
            >(value_op)
            {
                VisitWordCompare(this, value, kX64Test32, cont);
                return;
            } else {
                let projection = Operation::turboshaft_TryCast_const_1024_c504d::<
                    ProjectionOp,
                    { OperationT::<ProjectionOp>::turboshaft_opcode_f33da },
                >(value_op);
                if !projection.is_null() {
                    // Check if this is the overflow output projection of an
                    // OverflowCheckedBinop operation.
                    if (*projection).index == 1 {
                        // We cannot combine the OverflowCheckedBinop operation with this branch
                        // unless the 0th projection (the use of the actual value of the
                        // operation is either {OpIndex::Invalid()}, which means there's no use
                        // of the actual value, or was already defined, which means it is
                        // scheduled *AFTER* this branch).
                        let node = ProjectionOp::input(projection).base;
                        let binop = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_a00ff::<OverflowCheckedBinopOp, { OperationT::<OverflowCheckedBinopOp>::turboshaft_opcode_9a481 }>(V_AnyOrNone::new_OpIndex(node));
                        if !binop.is_null() && Self::CanDoBranchIfOverflowFusion(this, node) {
                            let is64 = op_eq_MaybeRegisterRepresentation(
                                (*binop).rep.base.base,
                                WordRepresentation::Word64().base.base,
                            );
                            FlagsContinuation::OverwriteAndNegateIfEqual(cont, kOverflow);
                            match (*binop).kind {
                                overflow_checked_binop_op_kind::kSignedAdd => {
                                    VisitBinop_FlagsContinuation_ptr(
                                        this,
                                        node,
                                        if is64 { kX64Add } else { kX64Add32 },
                                        cont,
                                    );
                                    return;
                                }
                                overflow_checked_binop_op_kind::kSignedSub => {
                                    VisitBinop_FlagsContinuation_ptr(
                                        this,
                                        node,
                                        if is64 { kX64Sub } else { kX64Sub32 },
                                        cont,
                                    );
                                    return;
                                }
                                overflow_checked_binop_op_kind::kSignedMul => {
                                    VisitBinop_FlagsContinuation_ptr(
                                        this,
                                        node,
                                        if is64 { kX64Imul } else { kX64Imul32 },
                                        cont,
                                    );
                                    return;
                                }
                                _ => {}
                            }
                            rt::fatal!(V8_Fatal, c"unreachable code");
                        }
                    }
                } else if Operation::turboshaft_Is_const_1005_d8ecd::<
                    { OperationT::<StackPointerGreaterThanOp>::turboshaft_opcode_f06c1 },
                >(value_op)
                {
                    FlagsContinuation::OverwriteAndNegateIfEqual(cont, kStackPointerGreaterThanCondition);
                    Self::VisitStackPointerGreaterThan_FlagsContinuation_ptr(this, value, cont);
                    return;
                }
            }
        }
        // Branch could not be combined with a compare, emit compare against 0.
        VisitCompareZero(this, user, value, kX64Cmp32, cont);
    }

    pub unsafe fn VisitSwitch(this: *mut Self, node: OpIndex, sw: *const SwitchInfo) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<SwitchOp>(V_AnyOrNone::new_OpIndex(node));
        let value_operand = OperandGenerator::UseRegister(&raw mut g.base, SwitchOp::input(op).base);
        // Emit either ArchTableSwitch or ArchBinarySearchSwitch.
        if (*this).enable_switch_jump_table_ {
            let table_space_cost: usize = 4usize.wrapping_add(SwitchInfo::value_range(sw));
            let table_time_cost: usize = 3;
            let lookup_space_cost: usize = 3usize.wrapping_add(2usize.wrapping_mul(SwitchInfo::case_count(sw)));
            let lookup_time_cost = SwitchInfo::case_count(sw);
            if SwitchInfo::case_count(sw) > 4
                && table_space_cost.wrapping_add(3 * table_time_cost)
                    <= lookup_space_cost.wrapping_add(3usize.wrapping_mul(lookup_time_cost))
                && SwitchInfo::min_value(sw) > i32::MIN
                && SwitchInfo::value_range(sw) <= InstructionSelector_VisitSwitch_kMaxTableSwitchValueRange
            {
                let mut index_operand = OperandGenerator::TempRegister(&raw mut g.base);
                if SwitchInfo::min_value(sw) != 0 {
                    // The leal automatically zero extends, so result is a valid 64-bit
                    // index.
                    Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                        this,
                        kX64Lea32 | AddressingModeField::base_encode_T_32665::<{ base_kShift_f0bc7 }>(kMode_MRI),
                        index_operand,
                        value_operand,
                        OperandGenerator::TempImmediate(&raw mut g.base, SwitchInfo::min_value(sw).wrapping_neg()),
                        0,
                        std::ptr::null_mut::<InstructionOperand>(),
                    );
                } else {
                    // Zero extend, because we use it as 64-bit index into the jump table.
                    if Self::ZeroExtendsWord32ToWord64(this, SwitchOp::input(op).base, 0) {
                        // Input value has already been zero-extended.
                        index_operand = value_operand;
                    } else {
                        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                            this,
                            kX64Movl,
                            index_operand,
                            value_operand,
                            0,
                            std::ptr::null_mut::<InstructionOperand>(),
                        );
                    }
                }
                // Generate a table lookup.
                Self::EmitTableSwitch(this, sw, &raw const index_operand);
                return;
            }
        }
        // Generate a tree of conditional jumps.
        Self::EmitBinarySearchSwitch(this, sw, &raw const value_operand);
    }
}

pub const InstructionSelector_VisitSwitch_kMaxTableSwitchValueRange: usize = 2 << 16;

impl InstructionSelector {
    pub unsafe fn VisitWord32Equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kEqual, node);
        let equal = (*this).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
        if (*this).base.MatchIntegralZero(ComparisonOp::right::<Any>(equal)) {
            Self::VisitWordCompareZero(this, node, ComparisonOp::left::<Any>(equal).base, &raw mut cont);
            return;
        }
        VisitWord32EqualImpl(this, node, &raw mut cont);
    }

    pub unsafe fn VisitInt32LessThan(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kSignedLessThan, node);
        VisitWordCompare(this, node, kX64Cmp32, &raw mut cont);
    }

    pub unsafe fn VisitInt32LessThanOrEqual(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kSignedLessThanOrEqual, node);
        VisitWordCompare(this, node, kX64Cmp32, &raw mut cont);
    }

    pub unsafe fn VisitUint32LessThan(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnsignedLessThan, node);
        VisitWordCompare(this, node, kX64Cmp32, &raw mut cont);
    }

    pub unsafe fn VisitUint32LessThanOrEqual(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnsignedLessThanOrEqual, node);
        VisitWordCompare(this, node, kX64Cmp32, &raw mut cont);
    }

    pub unsafe fn VisitWord64Equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kEqual, node);
        let equal = (*this).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
        if (*this).base.MatchIntegralZero(ComparisonOp::right::<Any>(equal)) {
            if Self::CanCover(this, node, ComparisonOp::left::<Any>(equal).base) {
                let left_op = (*this).base.Get(V_AnyOrNone::new_T::<Any>(ComparisonOp::left::<Any>(equal)));
                if Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_4d841 },
                    { OpMaskT_WordBinopOp_9473::turboshaft_value_b3bd4 },
                >(left_op)
                {
                    VisitWordCompare(this, ComparisonOp::left::<Any>(equal).base, kX64Cmp, &raw mut cont);
                    return;
                } else if Operation::turboshaft_Is_const_1005_782df::<
                    { turboshaft_mask_4d841 },
                    { OpMaskT_WordBinopOp_9616::turboshaft_value_5463a },
                >(left_op)
                {
                    VisitWordCompare(this, ComparisonOp::left::<Any>(equal).base, kX64Test, &raw mut cont);
                    return;
                }
            }
        }
        VisitWord64EqualImpl(this, node, &raw mut cont);
    }

    pub unsafe fn VisitInt32AddWithOverflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::FindProjection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::ForSet(kOverflow, ovf.value());
            VisitBinop_FlagsContinuation_ptr(this, node, kX64Add32, &raw mut cont);
            return;
        }
        rt::local!(cont, FlagsContinuation);
        FlagsContinuation::ctor(cont);
        VisitBinop_FlagsContinuation_ptr(this, node, kX64Add32, cont);
    }

    pub unsafe fn VisitInt32SubWithOverflow(this: *mut Self, node: OpIndex) {
        let ovf = Self::FindProjection(this, node, 1);
        if ovf.base.valid() {
            let mut cont = FlagsContinuation::ForSet(kOverflow, ovf.value());
            VisitBinop_FlagsContinuation_ptr(this, node, kX64Sub32, &raw mut cont);
            return;
        }
        rt::local!(cont, FlagsContinuation);
        FlagsContinuation::ctor(cont);
        VisitBinop_FlagsContinuation_ptr(this, node, kX64Sub32, cont);
    }

    pub unsafe fn VisitInt64LessThan(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kSignedLessThan, node);
        VisitWordCompare(this, node, kX64Cmp, &raw mut cont);
    }

    pub unsafe fn VisitInt64LessThanOrEqual(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kSignedLessThanOrEqual, node);
        VisitWordCompare(this, node, kX64Cmp, &raw mut cont);
    }

    pub unsafe fn VisitUint64LessThan(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnsignedLessThan, node);
        VisitWordCompare(this, node, kX64Cmp, &raw mut cont);
    }

    pub unsafe fn VisitUint64LessThanOrEqual(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnsignedLessThanOrEqual, node);
        VisitWordCompare(this, node, kX64Cmp, &raw mut cont);
    }

    pub unsafe fn VisitFloat32Equal(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnorderedEqual, node);
        VisitFloat32Compare(this, node, &raw mut cont);
    }

    pub unsafe fn VisitFloat32LessThan(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnsignedGreaterThan, node);
        VisitFloat32Compare(this, node, &raw mut cont);
    }

    pub unsafe fn VisitFloat32LessThanOrEqual(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnsignedGreaterThanOrEqual, node);
        VisitFloat32Compare(this, node, &raw mut cont);
    }

    pub unsafe fn VisitFloat64Equal(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
        let is_self_compare = ComparisonOp::left::<Any>(op).base.op_eq(ComparisonOp::right::<Any>(op).base);
        let mut cont = FlagsContinuation::ForSet(if is_self_compare { kIsNotNaN } else { kUnorderedEqual }, node);
        VisitFloat64Compare(this, node, &raw mut cont);
    }

    pub unsafe fn VisitFloat64LessThan(this: *mut Self, node: OpIndex) {
        // Check for the pattern
        //
        //   Float64LessThan(#0.0, Float64Abs(x))
        //
        // which TurboFan generates for NumberToBoolean in the general case,
        // and which evaluates to false if x is 0, -0 or NaN. We can compile
        // this to a simple (v)ucomisd using not_equal flags condition, which
        // avoids the costly Float64Abs.
        let cmp = (*this).base.Cast::<ComparisonOp>(V_AnyOrNone::new_OpIndex(node));
        if (*this).base.MatchZero(ComparisonOp::left::<Any>(cmp)) {
            let right_op = (*this).base.turboshaft_TryCast_V_AnyOrNone_const_100_d4c35::<FloatUnaryOp, { turboshaft_mask_4d841 }, { OpMaskT_FloatUnaryOp_bdfe::turboshaft_value_0bd0d }>(V_AnyOrNone::new_T::<Any>(ComparisonOp::right::<Any>(cmp)));
            if !right_op.is_null() {
                let mut cont = FlagsContinuation::ForSet(kNotEqual, node);
                let opcode: u32 = if Self::IsSupported(this, AVX) { kAVXFloat64Cmp } else { kSSEFloat64Cmp };
                VisitCompare_OpIndex(
                    this,
                    opcode,
                    ComparisonOp::left::<Any>(cmp).base,
                    FloatUnaryOp::input(right_op).base,
                    &raw mut cont,
                    false,
                );
                return;
            }
        }
        let mut cont = FlagsContinuation::ForSet(kUnsignedGreaterThan, node);
        VisitFloat64Compare(this, node, &raw mut cont);
    }

    pub unsafe fn VisitFloat64LessThanOrEqual(this: *mut Self, node: OpIndex) {
        let mut cont = FlagsContinuation::ForSet(kUnsignedGreaterThanOrEqual, node);
        VisitFloat64Compare(this, node, &raw mut cont);
    }

    pub unsafe fn VisitBitcastWord32PairToFloat64(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let bitcast = (*this).base.Cast::<BitcastWord32PairToFloat64Op>(V_AnyOrNone::new_OpIndex(node));
        let hi = BitcastWord32PairToFloat64Op::high_word32(bitcast).base;
        let lo = BitcastWord32PairToFloat64Op::low_word32(bitcast).base;
        // TODO(nicohartmann@): We could try to emit a better sequence here.
        let zero = InstructionSequence::AddImmediate(Self::sequence(this), &Constant::new_f64(0.0)).base;
        let temp = OperandGenerator::TempDoubleRegister(&raw mut g.base);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kSSEFloat64InsertHighWord32,
            temp,
            zero,
            OperandGenerator::Use(&raw mut g.base, hi),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kSSEFloat64InsertLowWord32,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            temp,
            OperandGenerator::Use(&raw mut g.base, lo),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitFloat64SilenceNaN(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<FloatUnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kSSEFloat64SilenceNaN,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, FloatUnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitMemoryBarrier(this: *mut Self, node: OpIndex) {
        let order = (*(*this).base.Cast::<MemoryBarrierOp>(V_AnyOrNone::new_OpIndex(node))).memory_order;
        // x64 is no weaker than release-acquire and only needs to emit an
        // instruction for SeqCst memory barriers.
        if order == atomic_memory_order::kSeqCst {
            let mut g = X64OperandGenerator::new(this);
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64MFence,
                OperandGenerator::NoOutput(&raw mut g.base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitWord32AtomicLoad(this: *mut Self, node: OpIndex) {
        let load_rep = InstructionSelector_LoadView::loaded_rep(&Self::load_view(this, node));
        // The memory order is ignored as both acquire and sequentially consistent
        // loads can emit MOV.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html
        Self::VisitLoad_OpIndex(this, node, node, GetLoadOpcode(load_rep));
    }

    pub unsafe fn VisitWord64AtomicLoad(this: *mut Self, node: OpIndex) {
        let load_rep = InstructionSelector_LoadView::loaded_rep(&Self::load_view(this, node));
        // The memory order is ignored as both acquire and sequentially consistent
        // loads can emit MOV.
        // https://www.cl.cam.ac.uk/~pes20/cpp/cpp0xmappings.html
        Self::VisitLoad_OpIndex(this, node, node, GetLoadOpcode(load_rep));
    }

    pub unsafe fn VisitWord32AtomicStore(this: *mut Self, node: OpIndex) {
        let store = Self::store_view(this, node);
        VisitStoreCommon(this, &raw const store);
    }

    pub unsafe fn VisitWord64AtomicStore(this: *mut Self, node: OpIndex) {
        let store = Self::store_view(this, node);
        VisitStoreCommon(this, &raw const store);
    }

    pub unsafe fn VisitWord32AtomicExchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode: ArchOpcode = if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int8()) {
            kAtomicExchangeInt8
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint8()) {
            kAtomicExchangeUint8
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int16()) {
            kAtomicExchangeInt16
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint16()) {
            kAtomicExchangeUint16
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int32())
            || op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint32())
        {
            kAtomicExchangeWord32
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        VisitAtomicExchange(this, node, opcode, atomic_width::kWord32, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn VisitWord64AtomicExchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode: ArchOpcode = if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint8()) {
            kAtomicExchangeUint8
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint16()) {
            kAtomicExchangeUint16
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint32()) {
            kAtomicExchangeWord32
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint64()) {
            kX64Word64AtomicExchangeUint64
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        VisitAtomicExchange(this, node, opcode, atomic_width::kWord64, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn VisitTaggedAtomicExchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let width = atomic_width::kWord32;
        VisitAtomicExchange(this, node, kAtomicExchangeWithWriteBarrier, width, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn VisitWord32AtomicCompareExchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode: ArchOpcode = if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int8()) {
            kAtomicCompareExchangeInt8
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint8()) {
            kAtomicCompareExchangeUint8
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int16()) {
            kAtomicCompareExchangeInt16
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint16()) {
            kAtomicCompareExchangeUint16
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int32())
            || op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint32())
        {
            kAtomicCompareExchangeWord32
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        VisitAtomicCompareExchange(this, node, opcode, atomic_width::kWord32, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn VisitWord64AtomicCompareExchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode: ArchOpcode = if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint8()) {
            kAtomicCompareExchangeUint8
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint16()) {
            kAtomicCompareExchangeUint16
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint32()) {
            kAtomicCompareExchangeWord32
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint64()) {
            kX64Word64AtomicCompareExchangeUint64
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        VisitAtomicCompareExchange(this, node, opcode, atomic_width::kWord64, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn VisitTaggedAtomicCompareExchange(this: *mut Self, node: OpIndex) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let width = atomic_width::kWord32;
        VisitAtomicCompareExchange(
            this,
            node,
            kAtomicCompareExchangeWithWriteBarrier,
            width,
            (*atomic_op).memory_access_kind,
        );
    }

    pub unsafe fn VisitWord32AtomicBinaryOperation(
        this: *mut Self,
        node: OpIndex,
        int8_op: ArchOpcode,
        uint8_op: ArchOpcode,
        int16_op: ArchOpcode,
        uint16_op: ArchOpcode,
        word32_op: ArchOpcode,
    ) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode: ArchOpcode = if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int8()) {
            int8_op
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint8()) {
            uint8_op
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int16()) {
            int16_op
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint16()) {
            uint16_op
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Int32())
            || op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint32())
        {
            word32_op
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        VisitAtomicBinop(this, node, opcode, atomic_width::kWord32, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn VisitWord32AtomicAdd(this: *mut Self, node: OpIndex) {
        Self::VisitWord32AtomicBinaryOperation(
            this,
            node,
            kAtomicAddInt8,
            kAtomicAddUint8,
            kAtomicAddInt16,
            kAtomicAddUint16,
            kAtomicAddWord32,
        );
    }

    pub unsafe fn VisitWord32AtomicSub(this: *mut Self, node: OpIndex) {
        Self::VisitWord32AtomicBinaryOperation(
            this,
            node,
            kAtomicSubInt8,
            kAtomicSubUint8,
            kAtomicSubInt16,
            kAtomicSubUint16,
            kAtomicSubWord32,
        );
    }

    pub unsafe fn VisitWord32AtomicAnd(this: *mut Self, node: OpIndex) {
        Self::VisitWord32AtomicBinaryOperation(
            this,
            node,
            kAtomicAndInt8,
            kAtomicAndUint8,
            kAtomicAndInt16,
            kAtomicAndUint16,
            kAtomicAndWord32,
        );
    }

    pub unsafe fn VisitWord32AtomicOr(this: *mut Self, node: OpIndex) {
        Self::VisitWord32AtomicBinaryOperation(
            this,
            node,
            kAtomicOrInt8,
            kAtomicOrUint8,
            kAtomicOrInt16,
            kAtomicOrUint16,
            kAtomicOrWord32,
        );
    }

    pub unsafe fn VisitWord32AtomicXor(this: *mut Self, node: OpIndex) {
        Self::VisitWord32AtomicBinaryOperation(
            this,
            node,
            kAtomicXorInt8,
            kAtomicXorUint8,
            kAtomicXorInt16,
            kAtomicXorUint16,
            kAtomicXorWord32,
        );
    }

    pub unsafe fn VisitWord64AtomicBinaryOperation(
        this: *mut Self,
        node: OpIndex,
        uint8_op: ArchOpcode,
        uint16_op: ArchOpcode,
        uint32_op: ArchOpcode,
        word64_op: ArchOpcode,
    ) {
        let atomic_op = (*this).base.Cast::<AtomicRMWOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode: ArchOpcode = if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint8()) {
            uint8_op
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint16()) {
            uint16_op
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint32()) {
            uint32_op
        } else if op_eq((*atomic_op).memory_rep, MemoryRepresentation::Uint64()) {
            word64_op
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code")
        };
        VisitAtomicBinop(this, node, opcode, atomic_width::kWord64, (*atomic_op).memory_access_kind);
    }

    pub unsafe fn VisitWord64AtomicAdd(this: *mut Self, node: OpIndex) {
        Self::VisitWord64AtomicBinaryOperation(
            this,
            node,
            kAtomicAddUint8,
            kAtomicAddUint16,
            kAtomicAddWord32,
            kX64Word64AtomicAddUint64,
        );
    }

    pub unsafe fn VisitWord64AtomicSub(this: *mut Self, node: OpIndex) {
        Self::VisitWord64AtomicBinaryOperation(
            this,
            node,
            kAtomicSubUint8,
            kAtomicSubUint16,
            kAtomicSubWord32,
            kX64Word64AtomicSubUint64,
        );
    }

    pub unsafe fn VisitWord64AtomicAnd(this: *mut Self, node: OpIndex) {
        Self::VisitWord64AtomicBinaryOperation(
            this,
            node,
            kAtomicAndUint8,
            kAtomicAndUint16,
            kAtomicAndWord32,
            kX64Word64AtomicAndUint64,
        );
    }

    pub unsafe fn VisitWord64AtomicOr(this: *mut Self, node: OpIndex) {
        Self::VisitWord64AtomicBinaryOperation(
            this,
            node,
            kAtomicOrUint8,
            kAtomicOrUint16,
            kAtomicOrWord32,
            kX64Word64AtomicOrUint64,
        );
    }

    pub unsafe fn VisitWord64AtomicXor(this: *mut Self, node: OpIndex) {
        Self::VisitWord64AtomicBinaryOperation(
            this,
            node,
            kAtomicXorUint8,
            kAtomicXorUint16,
            kAtomicXorWord32,
            kX64Word64AtomicXorUint64,
        );
    }

    pub unsafe fn VisitS128Const(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let mut val = rt::room!([u32; InstructionSelector_VisitS128Const_kUint32Immediates as usize]);
        let constant = (*this).base.Cast::<Simd128ConstantOp>(V_AnyOrNone::new_OpIndex(node));
        rt::memcpy_inline(
            &raw mut val as *mut rt::c_void,
            __Cr_array_b7f31::<u8, 16>::data_const(&raw const (*constant).value) as *const rt::c_void,
            kSimd128Size as usize,
        );
        // If all bytes are zeros or ones, avoid emitting code for generic constants
        let all_zeros = !(val[0] != 0 || val[1] != 0 || val[2] != 0 || val[3] != 0);
        let all_ones = val[0] == u32::MAX && val[1] == u32::MAX && val[2] == u32::MAX && val[3] == u32::MAX;
        let dst = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
        if all_zeros {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if all_ones {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SAllOnes | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_17446(
                this,
                kX64S128Const,
                dst,
                OperandGenerator::UseImmediate(&raw mut g.base, val[0] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, val[1] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, val[2] as i32),
                OperandGenerator::UseImmediate(&raw mut g.base, val[3] as i32),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }
}

pub const InstructionSelector_VisitS128Const_kUint32Immediates: i32 = (kSimd128Size as usize / size_of::<u32>()) as i32;

impl InstructionSelector {
    pub unsafe fn VisitS128Zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
            this,
            kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let input = Operation::input(op, 0);
        if X64OperandGenerator::CanBeImmediate(&raw mut g, input)
            && X64OperandGenerator::GetImmediateIntegerValue(&raw mut g, input) == 0
        {
            Self::Emit_u32_InstructionOperand_usize_InstructionOperand(
                this,
                kX64SZero | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64ISplat
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::Use(&raw mut g.base, input),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128SplatOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSplat
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::Use(&raw mut g.base, Simd128SplatOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128SplatOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSplat
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128SplatOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128SplatOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSplat
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128SplatOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256SplatOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSplat
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256SplatOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256SplatOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSplat
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256SplatOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x16Splat(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256SplatOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSplat
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256SplatOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2ExtractLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        let lane = (*op).lane as i32;
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FExtractLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4ExtractLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        let lane = (*op).lane as i32;
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FExtractLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8ExtractLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        let lane = (*op).lane as i32;
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FExtractLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2ExtractLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        let lane = (*op).lane as i32;
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IExtractLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4ExtractLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        let lane = (*op).lane as i32;
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IExtractLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8ExtractLaneS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        let lane = (*op).lane as i32;
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IExtractLaneS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16ExtractLaneS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        let lane = (*op).lane as i32;
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IExtractLaneS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, lane),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8ExtractLaneU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64Pextrw,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16ExtractLaneU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ExtractLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64Pextrb,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ExtractLaneOp::input(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8ReplaceLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ReplaceLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64FReplaceLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4ReplaceLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ReplaceLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64FReplaceLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::Use(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2ReplaceLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        // When no-AVX, define dst == src to save a move.
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        let op = (*this).base.Cast::<Simd128ReplaceLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64FReplaceLane
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            dst,
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8ReplaceLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ReplaceLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64Pinsrw,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::Use(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4ReplaceLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ReplaceLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64Pinsrd,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::Use(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2ReplaceLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ReplaceLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64Pinsrq,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::Use(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16ReplaceLane(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ReplaceLaneOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64Pinsrb,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128ReplaceLaneOp::into(op).base),
            OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
            OperandGenerator::Use(&raw mut g.base, Simd128ReplaceLaneOp::new_lane(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16ShrS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16ShrU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8ShrS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8ShrU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4ShrS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4ShrU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8ShrS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8ShrU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2ShrU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4ShrU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16Shl(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let output: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::UseRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                output,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd128Register(&raw mut g.base)];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShl
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                output,
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitI8x16ShrS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let output: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::UseRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                output,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd128Register(&raw mut g.base)];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                output,
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitI8x16ShrU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let output: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::UseRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Operation::input(op, 1)) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                output,
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd128Register(&raw mut g.base)];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                output,
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitF16x8DemoteF32x4Zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F16x8DemoteF32x4Zero,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8SConvertI16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F16x8SConvertI16x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8UConvertI16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F16x8UConvertI16x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4DemoteF64x2Zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F32x4DemoteF64x2Zero,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4PromoteLowF16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F32x4PromoteLowF16x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4SConvertI32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F32x4SConvertI32x4,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8SConvertI32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F32x8SConvertI32x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2ConvertLowI32x4S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F64x2ConvertLowI32x4S,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16SConvertI8x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x16SConvertI8x16,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16UConvertI8x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x16UConvertI8x16,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8SConvertF16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8SConvertF16x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8SConvertI8x16High(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8SConvertI8x16High,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8SConvertI8x16Low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8SConvertI8x16Low,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8UConvertF16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8UConvertF16x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8UConvertI8x16High(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8UConvertI8x16High,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8UConvertI8x16Low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8UConvertI8x16Low,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4SConvertI16x8High(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4SConvertI16x8High,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4SConvertI16x8Low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4SConvertI16x8Low,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4UConvertI16x8High(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4UConvertI16x8High,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4UConvertI16x8Low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4UConvertI16x8Low,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8SConvertI16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x8SConvertI16x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8UConvertI16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x8UConvertI16x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2SConvertI32x4High(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I64x2SConvertI32x4High,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2SConvertI32x4Low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I64x2SConvertI32x4Low,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2UConvertI32x4High(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I64x2UConvertI32x4High,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2UConvertI32x4Low(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I64x2UConvertI32x4Low,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x4SConvertI32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I64x4SConvertI32x4,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x4UConvertI32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I64x4UConvertI32x4,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FNeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8Sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSqrt
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FNeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSqrt
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FNeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSqrt
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2Sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSqrt
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FNeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Sqrt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64FSqrt
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64INeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8AllTrue(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAllTrue
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8BitMask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IBitMask
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64INeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4AllTrue(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAllTrue
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4BitMask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IBitMask
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64INeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64INeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2AllTrue(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAllTrue
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2BitMask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IBitMask
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16AllTrue(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAllTrue
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16BitMask(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IBitMask
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64INeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x32Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64IAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x32Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64INeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitS128Not(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64SNot
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitS256Not(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64SNot
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMax
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMin
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMax
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMin
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2Max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMax
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2Min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMin
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMax
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMin
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16GeU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16GtU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGtU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8GeU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8GtU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGtU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4GeU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4GtU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGtU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8GeU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8GtU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGtU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x4Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16GeU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16GtU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGtU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x32GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x32GeU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x32GtU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGtU
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x32Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64INe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16ExtMulI8x16S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16ExtMulI8x16S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16ExtMulI8x16S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16ExtMulI8x16U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16ExtMulI8x16U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16ExtMulI8x16U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16SConvertI32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16SConvertI32x8,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16SConvertI32x8,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16UConvertI32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16UConvertI32x8,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x16UConvertI32x8,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8ExtMulHighI8x16S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulHighI8x16S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulHighI8x16S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8ExtMulHighI8x16U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulHighI8x16U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulHighI8x16U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8ExtMulLowI8x16S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulLowI8x16S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulLowI8x16S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8ExtMulLowI8x16U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulLowI8x16U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8ExtMulLowI8x16U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8Q15MulRSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8Q15MulRSatS,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8Q15MulRSatS,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8RelaxedQ15MulRS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8RelaxedQ15MulRS,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8RelaxedQ15MulRS,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8SConvertI32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8SConvertI32x4,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8SConvertI32x4,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8UConvertI32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8UConvertI32x4,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I16x8UConvertI32x4,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4DotI16x8S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4DotI16x8S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4DotI16x8S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4ExtMulHighI16x8S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulHighI16x8S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulHighI16x8S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4ExtMulHighI16x8U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulHighI16x8U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulHighI16x8U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4ExtMulLowI16x8S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulLowI16x8S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulLowI16x8S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4ExtMulLowI16x8U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulLowI16x8U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x4ExtMulLowI16x8U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8DotI16x16S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x8DotI16x16S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x8DotI16x16S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8ExtMulI16x8S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x8ExtMulI16x8S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x8ExtMulI16x8S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8ExtMulI16x8U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x8ExtMulI16x8U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I32x8ExtMulI16x8U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2ExtMulHighI32x4S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulHighI32x4S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulHighI32x4S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2ExtMulHighI32x4U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulHighI32x4U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulHighI32x4U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2ExtMulLowI32x4S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulLowI32x4S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulLowI32x4S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2ExtMulLowI32x4U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulLowI32x4U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x2ExtMulLowI32x4U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4ExtMulI32x4S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x4ExtMulI32x4S,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x4ExtMulI32x4S,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4ExtMulI32x4U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x4ExtMulI32x4U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I64x4ExtMulI32x4U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16SConvertI16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x16SConvertI16x8,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x16SConvertI16x8,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16UConvertI16x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x16UConvertI16x8,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x16UConvertI16x8,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32SConvertI16x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x32SConvertI16x16,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x32SConvertI16x16,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32UConvertI16x16(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x32UConvertI16x16,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64I8x32UConvertI16x16,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x4Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF32x8Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Div(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FDiv
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FLt
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FNe
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x4Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64FSub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16AddSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16AddSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16MaxS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16MaxU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16MinS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16MinU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16RoundingAverageU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16SubSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x16SubSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8AddSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8AddSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8MaxS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8MaxU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8MinS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8MinU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8RoundingAverageU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8SubSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI16x8SubSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4MaxS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4MaxU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4MinS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4MinU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8MaxS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8MaxU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8MinS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8MinU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMul
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x8Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL32)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16AddSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16AddSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16MaxS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16MaxU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16MinS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16MinU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16RoundingAverageU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16SubSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x16SubSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAdd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32AddSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32AddSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IAddSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IEq
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32MaxS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32MaxU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMaxU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32MinS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32MinU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IMinU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32RoundingAverageU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IRoundingAverageU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32Sub(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISub
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32SubSatS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI8x32SubSatU(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ISubSatU
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitS128And(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SAnd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SAnd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitS128Or(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SOr
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SOr
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitS128Xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SXor
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SXor
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitS256And(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SAnd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SAnd
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitS256Or(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SOr
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SOr
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitS256Xor(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if Self::IsSupported(this, AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SXor
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SXor
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL8)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF16x8Add(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let code = kX64FAdd
            | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
            | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128);
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::TempSimd256Register(&raw mut g.base),
                OperandGenerator::TempSimd256Register(&raw mut g.base),
            ];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitF16x8Sub(this: *mut Self, node: OpIndex) {
        let mut operands = X64OperandGenerator::new(this);
        let operation = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let code = kX64FSub
            | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
            | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128);
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut operands.base, node),
                OperandGenerator::UseRegister(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::UseRegister(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::TempSimd256Register(&raw mut operands.base),
                OperandGenerator::TempSimd256Register(&raw mut operands.base),
            ];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut operands.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::UseUniqueRegister(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitF16x8Mul(this: *mut Self, node: OpIndex) {
        let mut operands = X64OperandGenerator::new(this);
        let operation = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let code = kX64FMul
            | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
            | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128);
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut operands.base, node),
                OperandGenerator::UseRegister(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::UseRegister(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::TempSimd256Register(&raw mut operands.base),
                OperandGenerator::TempSimd256Register(&raw mut operands.base),
            ];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut operands.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::UseUniqueRegister(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitF16x8Div(this: *mut Self, node: OpIndex) {
        let mut operands = X64OperandGenerator::new(this);
        let operation = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let code = kX64FDiv
            | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
            | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128);
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut operands.base, node),
                OperandGenerator::UseRegister(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::UseRegister(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 2] = [
                OperandGenerator::TempSimd256Register(&raw mut operands.base),
                OperandGenerator::TempSimd256Register(&raw mut operands.base),
            ];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                code,
                OperandGenerator::DefineAsRegister(&raw mut operands.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut operands.base, Simd128BinopOp::left(operation).base),
                OperandGenerator::UseUniqueRegister(&raw mut operands.base, Simd128BinopOp::right(operation).base),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitF16x8Eq(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FEq
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF16x8Le(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FLe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF16x8Lt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FLt
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF16x8Max(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMax
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF16x8Min(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FMin
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF16x8Ne(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64FNe
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL16)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitV128AnyTrue(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128TestOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64V128AnyTrue,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128TestOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn IsV128ZeroConst(selector: *mut InstructionSelector, node: OpIndex) -> bool {
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    let constant = Operation::turboshaft_TryCast_const_1024_c504d::<
        Simd128ConstantOp,
        { OperationT::<Simd128ConstantOp>::turboshaft_opcode_ebac3 },
    >(op);
    if !constant.is_null() {
        return Simd128ConstantOp::IsZero(constant);
    }
    false
}

pub unsafe fn MatchSimd128Constant(
    selector: *mut InstructionSelector,
    node: OpIndex,
    constant: *mut __Cr_array_b7f31<u8, 16>,
) -> bool {
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    let c = Operation::turboshaft_TryCast_const_1024_c504d::<
        Simd128ConstantOp,
        { OperationT::<Simd128ConstantOp>::turboshaft_opcode_ebac3 },
    >(op);
    if !c.is_null() {
        *constant = (*c).value;
        return true;
    }
    false
}

impl InstructionSelector {
    pub unsafe fn VisitS128Select(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128TernaryOp>(V_AnyOrNone::new_OpIndex(node));
        let input1_is_zero = IsV128ZeroConst(
            this,
            OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1).base,
        );
        let input2_is_zero = IsV128ZeroConst(
            this,
            OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2).base,
        );
        // AVX10 vpternlogd requires dst to alias the mask.
        let same_as_mask = !Self::IsSupported(this, AVX) || (UseAvx10_1() && !input1_is_zero && !input2_is_zero);
        let dst: InstructionOperand = if same_as_mask {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        };
        if input2_is_zero {
            // select(cond, input1, 0) -> and(cond, input1)
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SAnd | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1)
                        .base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if input1_is_zero {
            // select(cond, 0, input2) -> and(not(cond), input2)
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64SAndNot | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2)
                        .base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
                this,
                kX64SSelect | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2)
                        .base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitS256Select(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256TernaryOp>(V_AnyOrNone::new_OpIndex(node));
        // vpternlogd requires dst to alias the mask.
        let dst: InstructionOperand = if UseAvx10_1() {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        };
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64SSelect | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            dst,
            OperandGenerator::UseRegister(
                &raw mut g.base,
                OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0).base,
            ),
            OperandGenerator::UseRegister(
                &raw mut g.base,
                OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1).base,
            ),
            OperandGenerator::UseRegister(
                &raw mut g.base,
                OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2).base,
            ),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitS128AndNot(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        // andnps a b does ~a & b, but we want a & !b, so flip the input.
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64SAndNot | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            if Self::IsSupported(this, AVX) {
                OperandGenerator::DefineAsRegister(&raw mut g.base, node)
            } else {
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
            },
            OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitS256AndNot(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256BinopOp>(V_AnyOrNone::new_OpIndex(node));
        // andnps a b does ~a & b, but we want a & !b, so flip the input.
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64SAndNot | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            if Self::IsSupported(this, AVX) {
                OperandGenerator::DefineAsRegister(&raw mut g.base, node)
            } else {
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
            },
            OperandGenerator::UseRegister(&raw mut g.base, Simd256BinopOp::right(op)),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256BinopOp::left(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2Abs(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(
            this,
            node,
            Simd128UnaryOp::input(op).base,
            kX64FAbs
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
        );
    }

    pub unsafe fn VisitF64x2Neg(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(
            this,
            node,
            Simd128UnaryOp::input(op).base,
            kX64FNeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
        );
    }

    pub unsafe fn VisitF32x4UConvertI32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let value = Simd128UnaryOp::input(op).base;
        // F32x4SConvertI32x4 is more efficient than F32x4UConvertI32x4 on x64,
        // if the u32x4 input can fit into i32x4, we can use F32x4SConvertI32x4
        // instead. Input node with I32x4UConvertI16x8Low/I32x4UConvertI16x8High
        // opcode is one of this kinds.
        let mut can_use_sign_convert = false;
        let unop = Operation::turboshaft_TryCast_const_1024_c504d::<
            Simd128UnaryOp,
            { OperationT::<Simd128UnaryOp>::turboshaft_opcode_b2503 },
        >((*this).base.Get(V_AnyOrNone::new_OpIndex(value)));
        if !unop.is_null() {
            if (*unop).kind == simd128_unary_op_kind::kI32x4UConvertI16x8Low
                || (*unop).kind == simd128_unary_op_kind::kI32x4UConvertI16x8High
            {
                can_use_sign_convert = true;
            }
        }
        if can_use_sign_convert {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64F32x4SConvertI32x4,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64F32x4UConvertI32x4,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitF64x2Qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F64x2Qfma,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x2Qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F64x2Qfms,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F32x4Qfma,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x4Qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F32x4Qfms,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F64x4Qfma,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF64x4Qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F64x4Qfms,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F32x8Qfma,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF32x8Qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F32x8Qfms,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitF16x8Qfma(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
                this,
                kX64F16x8Qfma,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                OperandGenerator::UseAny(&raw mut g.base, Operation::input(op, 2)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F16x8Qfma,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 2)),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF16x8Qfms(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Get(V_AnyOrNone::new_OpIndex(node));
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
                this,
                kX64F16x8Qfms,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
                OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
                OperandGenerator::UseAny(&raw mut g.base, Operation::input(op, 2)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            this,
            kX64F16x8Qfms,
            OperandGenerator::UseRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 0)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Operation::input(op, 2)),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitI64x2Neg(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        // If AVX unsupported, make sure dst != src to avoid a move.
        let operand0: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base)
        } else {
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128UnaryOp::input(op).base)
        };
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64INeg
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            operand0,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2ShrS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128ShiftOp>(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        if X64OperandGenerator::CanBeImmediate(&raw mut g, Simd128ShiftOp::shift(op).base) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                OperandGenerator::UseRegister(&raw mut g.base, Simd128ShiftOp::input(op).base),
                OperandGenerator::UseImmediate_OpIndex(&raw mut g.base, Simd128ShiftOp::shift(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temp_count: i32 = 0;
            let mut temps = rt::room!([InstructionOperand; 1]);
            rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_1| {
                *e_1 = InstructionOperand::new()
            });
            let input: InstructionOperand;
            if UseAvx10_1() {
                input = OperandGenerator::UseRegister(&raw mut g.base, Simd128ShiftOp::input(op).base);
            } else {
                input = OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128ShiftOp::input(op).base);
                *(&raw mut temps as *mut InstructionOperand).offset(temp_count as isize) =
                    OperandGenerator::TempSimd128Register(&raw mut g.base);
                temp_count = temp_count.wrapping_add(1);
            }
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IShrS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                dst,
                input,
                OperandGenerator::UseRegister(&raw mut g.base, Simd128ShiftOp::shift(op).base),
                temp_count as usize,
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitI64x2Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode = kX64IMul
            | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
            | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128);
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                opcode,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd128Register(&raw mut g.base)];
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            opcode,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitI64x4Mul(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode = kX64IMul
            | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
            | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256);
        if UseAvx10_1() {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                opcode,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd256BinopOp::left(op)),
                OperandGenerator::UseRegister(&raw mut g.base, Simd256BinopOp::right(op)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd256Register(&raw mut g.base)];
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            opcode,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256BinopOp::left(op)),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256BinopOp::right(op)),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitI32x4SConvertF32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4SConvertF32x4,
            if Self::IsSupported(this, AVX) {
                OperandGenerator::DefineAsRegister(&raw mut g.base, node)
            } else {
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
            },
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8SConvertF32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x8SConvertF32x8,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4UConvertF32x4(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd128Register(&raw mut g.base),
            OperandGenerator::TempSimd128Register(&raw mut g.base),
        ];
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4UConvertF32x4,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitI32x8UConvertF32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 2] = [
            OperandGenerator::TempSimd256Register(&raw mut g.base),
            OperandGenerator::TempSimd256Register(&raw mut g.base),
        ];
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x8UConvertF32x8,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF32x8UConvertI32x8(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let value = Simd256UnaryOp::input(op);
        // F32x8SConvertI32x8 is more efficient than F32x8UConvertI32x8 on x64.
        let mut can_use_sign_convert = false;
        if (*this).base.turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ turboshaft_mask_dc9b0 }, { OpMaskT_Simd256UnaryOp_8bf3::turboshaft_value_26bc8 }>(V_AnyOrNone::new_OpIndex(value)) {
            can_use_sign_convert = true;
        }
        if can_use_sign_convert {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64F32x8SConvertI32x8,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64F32x8UConvertI32x8,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitExtractF128(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256Extract128LaneOp>(V_AnyOrNone::new_OpIndex(node));
        if (*op).lane == 0 {
            Self::EmitIdentity(this, node);
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64ExtractF128,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd256Extract128LaneOp::input(op).base),
                OperandGenerator::UseImmediate(&raw mut g.base, (*op).lane as i32),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitInt32AbsWithOverflow(this: *mut Self, node: OpIndex) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitInt64AbsWithOverflow(this: *mut Self, node: OpIndex) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// Returns true if shuffle can be decomposed into two 16x4 half shuffles
/// followed by a 16x8 blend.
/// E.g. [3 2 1 0 15 14 13 12].
pub unsafe fn TryMatch16x8HalfShuffle(shuffle16x8: *mut u8, blend_mask: *mut u8) -> bool {
    *blend_mask = 0;
    for i in 0..8i32 {
        if (*shuffle16x8.offset(i as isize) & 4) as i32 != (i & 4) {
            return false;
        }
        *blend_mask |= (if *shuffle16x8.offset(i as isize) > 7 { 1i32 } else { 0i32 } << i) as u8;
    }
    true
}

pub unsafe fn TryMatchShufps(shuffle32x4: *const u8) -> bool {
    // shufps can be used if the first 2 indices select the first input [0-3], and
    // the other 2 indices select the second input [4-7].
    *shuffle32x4.add(0) < 4 && *shuffle32x4.add(1) < 4 && *shuffle32x4.add(2) > 3 && *shuffle32x4.add(3) > 3
}

pub unsafe fn TryMatchOneInputIsZeros(
    selector: *mut InstructionSelector,
    view: *mut InstructionSelector_SimdShuffleView,
    shuffle: *mut u8,
    needs_swap: *mut bool,
) -> bool {
    *needs_swap = false;
    let input0_is_zero = IsV128ZeroConst(selector, InstructionSelector_SimdShuffleView::input(view, 0));
    let input1_is_zero = IsV128ZeroConst(selector, InstructionSelector_SimdShuffleView::input(view, 1));
    if !input0_is_zero && !input1_is_zero {
        return false;
    }
    if input0_is_zero {
        *needs_swap = true;
    }
    true
}

impl InstructionSelector {
    pub unsafe fn VisitI8x16Shuffle(this: *mut Self, node: OpIndex) {
        rt::local!(shuffle, [u8; kSimd128Size as usize]);
        let mut is_swizzle = false;
        let mut view = rt::room!(InstructionSelector_SimdShuffleView);
        Self::simd_shuffle_view(&raw mut view, this, node);
        let _view = rt::guard(&raw mut view);
        Self::CanonicalizeShuffle_16_16(this, &raw mut view, shuffle as *mut u8, &raw mut is_swizzle);
        let mut imm_count: i32 = 0;
        rt::local!(imms, [u32; InstructionSelector_VisitI8x16Shuffle_kMaxImms as usize]);
        let mut temp_count: i32 = 0;
        let mut temps = rt::room!([InstructionOperand; InstructionSelector_VisitI8x16Shuffle_kMaxTemps as usize]);
        rt::construct_array(&raw mut temps as *mut InstructionOperand, rt::len(&raw const temps), |e_1| {
            *e_1 = InstructionOperand::new()
        });
        let mut g = X64OperandGenerator::new(this);
        // Swizzles don't generally need DefineSameAsFirst to avoid a move.
        let mut no_same_as_first = is_swizzle;
        // We generally need UseRegister for input0, Use for input1.
        // TODO(v8:9198): We don't have 16-byte alignment for SIMD operands yet, but
        // we retain this logic (continue setting these in the various shuffle match
        // clauses), but ignore it when selecting registers or slots.
        let mut src0_needs_reg = true;
        let mut src1_needs_reg = false;
        let mut opcode = kX64I8x16Shuffle; // general shuffle is the default
        let mut offset: u8 = 0;
        let mut shuffle32x4 = rt::room!([u8; 4]);
        rt::local!(shuffle16x8, [u8; 8]);
        let mut index: i32 = 0;
        let mut arch_shuffle = std::ptr::null::<ShuffleEntry_16_void>();
        let mut needs_swap = false;
        if SimdShuffle::TryMatchConcat(shuffle as *const u8, &raw mut offset) {
            if SimdShuffle::TryMatch32x4Rotate(shuffle as *const u8, &raw mut shuffle32x4 as *mut u8, is_swizzle) {
                let shuffle_mask = SimdShuffle::PackShuffle4(&raw mut shuffle32x4 as *mut u8);
                opcode = kX64S32x4Rotate;
                let v_2 = imm_count;
                imm_count = v_2.wrapping_add(1);
                *(imms as *mut u32).offset(v_2 as isize) = shuffle_mask as u32;
            } else {
                // Swap inputs from the normal order for (v)palignr.
                Self::SwapShuffleInputs(this, &raw mut view);
                is_swizzle = false; // It's simpler to just handle the general case.
                no_same_as_first = CpuFeatures::IsSupported(AVX);
                // TODO(v8:9608): also see v8:9083
                src1_needs_reg = true;
                opcode = kX64S8x16Alignr;
                // palignr takes a single imm8 offset.
                let v_3 = imm_count;
                imm_count = v_3.wrapping_add(1);
                *(imms as *mut u32).offset(v_3 as isize) = offset as u32;
            }
        } else if SimdShuffle::TryMatchArchShuffle_16(shuffle as *const u8, is_swizzle, &raw mut arch_shuffle) {
            opcode = (*arch_shuffle).opcode;
            src0_needs_reg = (*arch_shuffle).src0_needs_reg;
            // SSE can't take advantage of both operands in registers and needs
            // same-as-first.
            src1_needs_reg = (*arch_shuffle).src1_needs_reg;
            no_same_as_first = Self::IsSupported(this, AVX) && (*arch_shuffle).no_same_as_first_if_avx;
        } else if SimdShuffle::TryMatch32x4Shuffle(shuffle as *const u8, &raw mut shuffle32x4 as *mut u8) {
            let shuffle_mask = SimdShuffle::PackShuffle4(&raw mut shuffle32x4 as *mut u8);
            if is_swizzle {
                if SimdShuffle::TryMatchIdentity(shuffle as *const u8) {
                    // Bypass normal shuffle code generation in this case.
                    let input = InstructionSelector_SimdShuffleView::input(&raw const view, 0);
                    // EmitIdentity
                    Self::MarkAsUsed(this, input);
                    Self::MarkAsDefined(this, node);
                    Self::SetRename(this, node, input);
                    return;
                } else {
                    // pshufd takes a single imm8 shuffle mask.
                    opcode = kX64S32x4Swizzle;
                    no_same_as_first = true;
                    // TODO(v8:9083): This doesn't strictly require a register, forcing the
                    // swizzles to always use registers until generation of incorrect memory
                    // operands can be fixed.
                    src0_needs_reg = true;
                    let v_4 = imm_count;
                    imm_count = v_4.wrapping_add(1);
                    *(imms as *mut u32).offset(v_4 as isize) = shuffle_mask as u32;
                }
            } else {
                // 2 operand shuffle
                // A blend is more efficient than a general 32x4 shuffle; try it first.
                if SimdShuffle::TryMatchBlend(shuffle as *const u8) {
                    opcode = kX64S16x8Blend;
                    let mut blend_mask = SimdShuffle::PackBlend4(&raw mut shuffle32x4 as *const u8);
                    let v_5 = imm_count;
                    imm_count = v_5.wrapping_add(1);
                    *(imms as *mut u32).offset(v_5 as isize) = blend_mask as u32;
                    no_same_as_first = CpuFeatures::IsSupported(AVX);
                } else if TryMatchShufps(&raw mut shuffle32x4 as *const u8) {
                    opcode = kX64Shufps;
                    let mask = SimdShuffle::PackShuffle4(&raw mut shuffle32x4 as *mut u8);
                    let v_6 = imm_count;
                    imm_count = v_6.wrapping_add(1);
                    *(imms as *mut u32).offset(v_6 as isize) = mask as u32;
                    src1_needs_reg = true;
                    no_same_as_first = Self::IsSupported(this, AVX);
                } else {
                    opcode = kX64S32x4Shuffle;
                    no_same_as_first = true;
                    // TODO(v8:9083): src0 and src1 is used by pshufd in codegen, which
                    // requires memory to be 16-byte aligned, since we cannot guarantee that
                    // yet, force using a register here.
                    src0_needs_reg = true;
                    src1_needs_reg = true;
                    let v_7 = imm_count;
                    imm_count = v_7.wrapping_add(1);
                    *(imms as *mut u32).offset(v_7 as isize) = shuffle_mask as u32;
                    let mut blend_mask = SimdShuffle::PackBlend4(&raw mut shuffle32x4 as *const u8);
                    let v_8 = imm_count;
                    imm_count = v_8.wrapping_add(1);
                    *(imms as *mut u32).offset(v_8 as isize) = blend_mask as u32;
                }
            }
        } else if SimdShuffle::TryMatch16x8Shuffle(shuffle as *const u8, shuffle16x8 as *mut u8) {
            let mut blend_mask: u8 = 0;
            if SimdShuffle::TryMatchBlend(shuffle as *const u8) {
                opcode = kX64S16x8Blend;
                blend_mask = SimdShuffle::PackBlend8(shuffle16x8 as *const u8);
                let v_9 = imm_count;
                imm_count = v_9.wrapping_add(1);
                *(imms as *mut u32).offset(v_9 as isize) = blend_mask as u32;
                no_same_as_first = CpuFeatures::IsSupported(AVX);
            } else if SimdShuffle::TryMatchSplat::<8, 2>(shuffle as *const u8, &raw mut index) {
                opcode = kX64S16x8Dup;
                src0_needs_reg = false;
                let v_10 = imm_count;
                imm_count = v_10.wrapping_add(1);
                *(imms as *mut u32).offset(v_10 as isize) = index as u32;
            } else if TryMatch16x8HalfShuffle(shuffle16x8 as *mut u8, &raw mut blend_mask) {
                opcode = if is_swizzle { kX64S16x8HalfShuffle1 } else { kX64S16x8HalfShuffle2 };
                // Half-shuffles don't need DefineSameAsFirst or UseRegister(src0).
                no_same_as_first = true;
                src0_needs_reg = false;
                let mask_lo = SimdShuffle::PackShuffle4(shuffle16x8 as *mut u8);
                let mask_hi = SimdShuffle::PackShuffle4((shuffle16x8 as *mut u8).add(4));
                let v_11 = imm_count;
                imm_count = v_11.wrapping_add(1);
                *(imms as *mut u32).offset(v_11 as isize) = mask_lo as u32;
                let v_12 = imm_count;
                imm_count = v_12.wrapping_add(1);
                *(imms as *mut u32).offset(v_12 as isize) = mask_hi as u32;
                if !is_swizzle {
                    let v_13 = imm_count;
                    imm_count = v_13.wrapping_add(1);
                    *(imms as *mut u32).offset(v_13 as isize) = blend_mask as u32;
                }
            }
        } else if SimdShuffle::TryMatchSplat_16_16_16(shuffle as *const u8, &raw mut index) {
            opcode = kX64S8x16Dup;
            no_same_as_first = false;
            src0_needs_reg = true;
            let v_14 = imm_count;
            imm_count = v_14.wrapping_add(1);
            *(imms as *mut u32).offset(v_14 as isize) = index as u32;
        } else if TryMatchOneInputIsZeros(this, &raw mut view, shuffle as *mut u8, &raw mut needs_swap) {
            is_swizzle = true;
            // Swap zeros to input1
            if needs_swap {
                Self::SwapShuffleInputs(this, &raw mut view);
                for i in 0..kSimd128Size {
                    *(shuffle as *mut u8).offset(i as isize) ^= kSimd128Size as u8;
                }
            }
            if SimdShuffle::TryMatchByteToDwordZeroExtend(shuffle as *const u8) {
                opcode = kX64I32X4ShiftZeroExtendI8x16;
                no_same_as_first = true;
                src0_needs_reg = true;
                let v_15 = imm_count;
                imm_count = v_15.wrapping_add(1);
                *(imms as *mut u32).offset(v_15 as isize) = (*shuffle)[0] as u32;
            } else {
                // If the most significant bit (bit 7) of each byte of the shuffle control
                // mask is set, then constant zero is written in the result byte. Input1
                // is zeros now, we can avoid using input1 by setting bit 7 of shuffle[i]
                // to 1.
                for i in 0..kSimd128Size {
                    if *(shuffle as *mut u8).offset(i as isize) as i32 >= kSimd128Size {
                        *(shuffle as *mut u8).offset(i as isize) = 0x80;
                    }
                }
            }
        }
        if opcode == kX64I8x16Shuffle {
            // Use same-as-first for general swizzle, but not shuffle.
            no_same_as_first = !is_swizzle;
            src0_needs_reg = !no_same_as_first;
            *(imms as *mut u32).offset({
                let v_16 = imm_count;
                imm_count = v_16.wrapping_add(1);
                v_16
            } as isize) = SimdShuffle::Pack4Lanes(shuffle as *const u8) as u32;
            *(imms as *mut u32).offset({
                let v_17 = imm_count;
                imm_count = v_17.wrapping_add(1);
                v_17
            } as isize) = SimdShuffle::Pack4Lanes((shuffle as *mut u8).add(4)) as u32;
            *(imms as *mut u32).offset({
                let v_18 = imm_count;
                imm_count = v_18.wrapping_add(1);
                v_18
            } as isize) = SimdShuffle::Pack4Lanes((shuffle as *mut u8).add(8)) as u32;
            *(imms as *mut u32).offset({
                let v_19 = imm_count;
                imm_count = v_19.wrapping_add(1);
                v_19
            } as isize) = SimdShuffle::Pack4Lanes((shuffle as *mut u8).add(12)) as u32;
            *(&raw mut temps as *mut InstructionOperand).offset(temp_count as isize) =
                OperandGenerator::TempSimd128Register(&raw mut g.base);
            temp_count = temp_count.wrapping_add(1);
        }
        // Use DefineAsRegister(node) and Use(src0) if we can without forcing an extra
        // move instruction in the CodeGenerator.
        let input0 = InstructionSelector_SimdShuffleView::input(&raw const view, 0);
        let mut dst: InstructionOperand = if no_same_as_first {
            OperandGenerator::DefineAsRegister(
                &raw mut g.base,
                InstructionSelector_SimdShuffleView::to_OpIndex(&raw const view),
            )
        } else {
            OperandGenerator::DefineSameAsFirst(
                &raw mut g.base,
                InstructionSelector_SimdShuffleView::to_OpIndex(&raw const view),
            )
        };
        // TODO(v8:9198): Use src0_needs_reg when we have memory alignment for SIMD.
        // We only need a unique register for input0 if we use temp registers.
        let src0: InstructionOperand = if temp_count != 0 {
            OperandGenerator::UseUniqueRegister(&raw mut g.base, input0)
        } else {
            OperandGenerator::UseRegister(&raw mut g.base, input0)
        };
        let mut input_count: i32 = 0;
        rt::local!(
            inputs,
            [InstructionOperand;
                (2 + InstructionSelector_VisitI8x16Shuffle_kMaxImms + InstructionSelector_VisitI8x16Shuffle_kMaxTemps)
                    as usize]
        );
        rt::construct_array(inputs as *mut InstructionOperand, rt::len(inputs), |e_20| {
            *e_20 = InstructionOperand::new()
        });
        *(inputs as *mut InstructionOperand).offset(input_count as isize) = src0;
        input_count = input_count.wrapping_add(1);
        if !is_swizzle {
            let input1 = InstructionSelector_SimdShuffleView::input(&raw const view, 1);
            // TODO(v8:9198): Use src1_needs_reg when we have memory alignment for SIMD.
            // We only need a unique register for input1 if we use temp registers.
            *(inputs as *mut InstructionOperand).offset(input_count as isize) = if temp_count != 0 {
                OperandGenerator::UseUniqueRegister(&raw mut g.base, input1)
            } else {
                OperandGenerator::UseRegister(&raw mut g.base, input1)
            };
            input_count = input_count.wrapping_add(1);
        }
        for i in 0..imm_count {
            *(inputs as *mut InstructionOperand).offset(input_count as isize) =
                OperandGenerator::UseImmediate(&raw mut g.base, *(imms as *mut u32).offset(i as isize) as i32);
            input_count = input_count.wrapping_add(1);
        }
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            opcode,
            1,
            &raw mut dst,
            input_count as usize,
            inputs as *mut InstructionOperand,
            temp_count as usize,
            &raw mut temps as *mut InstructionOperand,
        );
    }
}

pub const InstructionSelector_VisitI8x16Shuffle_kMaxImms: i32 = 6;

pub const InstructionSelector_VisitI8x16Shuffle_kMaxTemps: i32 = 2;

impl InstructionSelector {
    pub unsafe fn VisitI8x16Swizzle(this: *mut Self, node: OpIndex) {
        let mut opcode = kX64I8x16Swizzle;
        let binop = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let relaxed = (*binop).kind == simd128_binop_op_kind::kI8x16RelaxedSwizzle;
        let left = Simd128BinopOp::left(binop).base;
        let right = Simd128BinopOp::right(binop).base;
        if relaxed {
            opcode |= BitField_i32_23_9::base_encode_i32_4bdc3::<
                { BitField_i32_23_9::base_kMax_140e4 },
                { base_kShift_ac8b2 },
            >(true as i32);
        } else {
            rt::local!(imms, __Cr_array_b7f31<u8, 16>);
            if MatchSimd128Constant(this, right, imms) {
                // If the indices vector is a const, check if they are in range, or if the
                // top bit is set, then we can avoid the paddusb in the codegen and simply
                // emit a pshufb.
                opcode |= BitField_i32_23_9::base_encode_i32_4bdc3::<
                    { BitField_i32_23_9::base_kMax_140e4 },
                    { base_kShift_ac8b2 },
                >(SimdSwizzle::AllInRangeOrTopBitSet(*imms) as i32);
            }
        }
        let mut g = X64OperandGenerator::new(this);
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            opcode,
            if Self::IsSupported(this, AVX) {
                OperandGenerator::DefineAsRegister(&raw mut g.base, node)
            } else {
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
            },
            OperandGenerator::UseRegister(&raw mut g.base, left),
            OperandGenerator::UseRegister(&raw mut g.base, right),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

pub unsafe fn VisitRelaxedLaneSelect(selector: *mut InstructionSelector, node: OpIndex, code: u32) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Get(V_AnyOrNone::new_OpIndex(node));
    // pblendvb/blendvps/blendvpd copies src2 when mask is set, opposite from Wasm
    // semantics. Node's inputs are: mask, lhs, rhs (determined in
    // wasm-compiler.cc).
    if InstructionSelector::IsSupported(selector, AVX) {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            selector,
            code,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 0)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    } else {
        // SSE4.1 pblendvb/blendvps/blendvpd requires xmm0 to hold the mask as an
        // implicit operand.
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
            selector,
            code,
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 2)),
            OperandGenerator::UseRegister(&raw mut g.base, Operation::input(op, 1)),
            OperandGenerator::UseFixed_XMMRegister(&raw mut g.base, Operation::input(op, 0), xmm0),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }
}

impl InstructionSelector {
    pub unsafe fn VisitI8x16RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Pblendvb | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
        );
    }

    pub unsafe fn VisitI16x8RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Pblendvb | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
        );
    }

    pub unsafe fn VisitI32x4RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Blendvps | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
        );
    }

    pub unsafe fn VisitI64x2RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Blendvpd | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
        );
    }

    pub unsafe fn VisitI8x32RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Pblendvb | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
        );
    }

    pub unsafe fn VisitI16x16RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Pblendvb | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
        );
    }

    pub unsafe fn VisitI32x8RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Blendvps | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
        );
    }

    pub unsafe fn VisitI64x4RelaxedLaneSelect(this: *mut Self, node: OpIndex) {
        VisitRelaxedLaneSelect(
            this,
            node,
            kX64Blendvpd | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
        );
    }
}

pub unsafe fn VisitF16x8PminOrPmax(selector: *mut InstructionSelector, node: OpIndex, opcode: ArchOpcode) {
    let mut g = X64OperandGenerator::new(selector);
    let op = (*selector).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
    let dst = OperandGenerator::DefineAsRegister(&raw mut g.base, node);
    let instr_code = opcode | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128);
    if UseAvx10_1() {
        InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            selector,
            instr_code,
            dst,
            OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
        return;
    }
    let mut temps: [InstructionOperand; 2] = [
        OperandGenerator::TempSimd256Register(&raw mut g.base),
        OperandGenerator::TempSimd256Register(&raw mut g.base),
    ];
    let temp_count: usize = rt::len(&raw const temps);
    InstructionSelector::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
        selector,
        instr_code,
        dst,
        OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
        OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
        temp_count,
        &raw mut temps as *mut InstructionOperand,
    );
}

impl InstructionSelector {
    pub unsafe fn VisitF16x8Pmin(this: *mut Self, node: OpIndex) { VisitF16x8PminOrPmax(this, node, kX64Minph); }

    pub unsafe fn VisitF16x8Pmax(this: *mut Self, node: OpIndex) { VisitF16x8PminOrPmax(this, node, kX64Maxph); }

    pub unsafe fn VisitF16x8DemoteF64x2Zero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut temps: [InstructionOperand; 3] = [
            OperandGenerator::TempRegister(&raw mut g.base),
            OperandGenerator::TempSimd128Register(&raw mut g.base),
            OperandGenerator::TempSimd128Register(&raw mut g.base),
        ];
        let temp_count: usize = rt::len(&raw const temps);
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F16x8DemoteF64x2Zero,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            temp_count,
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF32x4Pmin(this: *mut Self, node: OpIndex) { VisitMinOrMax::<1>(this, node, kX64Minps, true); }

    pub unsafe fn VisitF32x4Pmax(this: *mut Self, node: OpIndex) { VisitMinOrMax::<1>(this, node, kX64Maxps, true); }

    pub unsafe fn VisitF64x2Pmin(this: *mut Self, node: OpIndex) { VisitMinOrMax::<1>(this, node, kX64Minpd, true); }

    pub unsafe fn VisitF64x2Pmax(this: *mut Self, node: OpIndex) { VisitMinOrMax::<1>(this, node, kX64Maxpd, true); }

    pub unsafe fn VisitF32x8Pmin(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64F32x8Pmin, true);
    }

    pub unsafe fn VisitF32x8Pmax(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64F32x8Pmax, true);
    }

    pub unsafe fn VisitF64x4Pmin(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64F64x4Pmin, true);
    }

    pub unsafe fn VisitF64x4Pmax(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<2>(this, node, kX64F64x4Pmax, true);
    }

    pub unsafe fn VisitF32x4RelaxedMin(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<1>(this, node, kX64Minps, false);
    }

    pub unsafe fn VisitF32x4RelaxedMax(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<1>(this, node, kX64Maxps, false);
    }

    pub unsafe fn VisitF64x2RelaxedMin(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<1>(this, node, kX64Minpd, false);
    }

    pub unsafe fn VisitF64x2RelaxedMax(this: *mut Self, node: OpIndex) {
        VisitMinOrMax::<1>(this, node, kX64Maxpd, false);
    }

    pub unsafe fn VisitI32x4ExtAddPairwiseI16x8S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4ExtAddPairwiseI16x8S,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8ExtAddPairwiseI16x16S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x8ExtAddPairwiseI16x16S,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4ExtAddPairwiseI16x8U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4ExtAddPairwiseI16x8U,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8ExtAddPairwiseI16x16U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x8ExtAddPairwiseI16x16U,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8ExtAddPairwiseI8x16S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        // Codegen depends on dst != src.
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8ExtAddPairwiseI8x16S,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16ExtAddPairwiseI8x32S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x16ExtAddPairwiseI8x32S,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x8ExtAddPairwiseI8x16U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x8ExtAddPairwiseI8x16U,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI16x16ExtAddPairwiseI8x32U(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I16x16ExtAddPairwiseI8x32U,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI8x16Popcnt(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        if UseAvx10_1() {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64I8x16Popcnt,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd128Register(&raw mut g.base)];
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I8x16Popcnt,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitF64x2ConvertLowI32x4U(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64F64x2ConvertLowI32x4U,
            dst,
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4TruncSatF64x2SZero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        if CpuFeatures::IsSupported(AVX) {
            // Requires dst != src.
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64I32x4TruncSatF64x2SZero,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64I32x4TruncSatF64x2SZero,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI32x4TruncSatF64x2UZero(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if CpuFeatures::IsSupported(AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsFirst(&raw mut g.base, node)
        };
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x4TruncSatF64x2UZero,
            dst,
            OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4RelaxedTruncF64x2SZero(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(this, node, Simd128UnaryOp::input(op).base, kX64Cvttpd2dq);
    }

    pub unsafe fn VisitI32x4RelaxedTruncF64x2UZero(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(this, node, Simd128UnaryOp::input(op).base, kX64I32x4TruncF64x2UZero);
    }

    pub unsafe fn VisitI32x4RelaxedTruncF32x4S(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(
            this,
            node,
            Simd128UnaryOp::input(op).base,
            kX64Cvttps2dq | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
        );
    }

    pub unsafe fn VisitI32x4RelaxedTruncF32x4U(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd128Register(&raw mut g.base)];
        if Self::IsSupported(this, AVX) {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64I32x4TruncF32x4U,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                kX64I32x4TruncF32x4U,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitI32x8RelaxedTruncF32x8S(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        VisitFloatUnop(
            this,
            node,
            Simd256UnaryOp::input(op),
            kX64Cvttps2dq | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
        );
    }

    pub unsafe fn VisitI32x8RelaxedTruncF32x8U(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd256UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut g = X64OperandGenerator::new(this);
        let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd256Register(&raw mut g.base)];
        Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
            this,
            kX64I32x8TruncF32x8U,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256UnaryOp::input(op)),
            rt::len(&raw const temps),
            &raw mut temps as *mut InstructionOperand,
        );
    }

    pub unsafe fn VisitI64x2GtS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        if CpuFeatures::IsSupported(AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if CpuFeatures::IsSupported(SSE4_2) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGtS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x2GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        if CpuFeatures::IsSupported(AVX) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGeS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else if CpuFeatures::IsSupported(SSE4_2) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGeS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
                this,
                kX64IGeS
                    | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                    | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128),
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn VisitI64x4GeS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256BinopOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64IGeS
                | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
                | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV256),
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256BinopOp::left(op)),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256BinopOp::right(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI64x2Abs(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let opcode = kX64IAbs
            | LaneSizeField::base_encode_T_32665::<{ base_kShift_ac8b2 }>(lane_size::kL64)
            | VectorLengthField::base_encode_T_32665::<{ base_kShift_65137 }>(vector_length::kV128);
        if UseAvx10_1() {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                opcode,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
            return;
        }
        if Self::IsSupported(this, AVX) {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                opcode,
                OperandGenerator::DefineAsRegister(&raw mut g.base, node),
                OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            Self::Emit_u32_InstructionOperand_InstructionOperand_usize(
                this,
                opcode,
                OperandGenerator::DefineSameAsFirst(&raw mut g.base, node),
                OperandGenerator::UseRegister(&raw mut g.base, Simd128UnaryOp::input(op).base),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        }
    }

    pub unsafe fn CanOptimizeF64x2PromoteLowF32x4(this: *mut Self, node: OpIndex) -> bool {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let input = Simd128UnaryOp::input(op);
        (*this).base.turboshaft_Is_V_AnyOrNone_const_95_834cb::<{ OpMaskT_ad4c::mask }, { OpMaskT_ad4c::turboshaft_value_f7705 }>(V_AnyOrNone::new_T::<WordWithBits<128>>(input)) && Self::CanCover(this, node, input.base)
    }

    pub unsafe fn VisitF64x2PromoteLowF32x4(this: *mut Self, node: OpIndex) {
        let op = (*this).base.Cast::<Simd128UnaryOp>(V_AnyOrNone::new_OpIndex(node));
        let mut code = kX64F64x2PromoteLowF32x4;
        if Self::CanOptimizeF64x2PromoteLowF32x4(this, node) {
            let input = Simd128UnaryOp::input(op);
            let load_transform =
                (*this).base.Cast::<Simd128LoadTransformOp>(V_AnyOrNone::new_T::<WordWithBits<128>>(input));
            if (*load_transform).load_kind.with_trap_handler() {
                code |= AccessModeField::base_encode_T_ab1f7::<{ base_kShift_c1c55 }>(kMemoryAccessTrapping);
            }
            // LoadTransforms cannot be eliminated, so they are visited even if
            // unused. Mark it as defined so that we don't visit it.
            Self::MarkAsDefined(this, input.base);
            Self::VisitLoad_OpIndex(this, node, input.base, code);
            return;
        }
        VisitRR(this, node, code);
    }

    pub unsafe fn VisitI16x8DotI8x16I7x16S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128BinopOp>(V_AnyOrNone::new_OpIndex(node));
        let dst: InstructionOperand = if Self::IsSupported(this, AVX) {
            OperandGenerator::DefineAsRegister(&raw mut g.base, node)
        } else {
            OperandGenerator::DefineSameAsInput(&raw mut g.base, node, 1)
        };
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64I16x8DotI8x16I7x16S,
            dst,
            OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::left(op).base),
            OperandGenerator::UseRegister(&raw mut g.base, Simd128BinopOp::right(op).base),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x4DotI8x16I7x16AddS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd128TernaryOp>(V_AnyOrNone::new_OpIndex(node));
        if CpuFeatures::IsSupported(AVX_VNNI) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
                this,
                kX64I32x4DotI8x16I7x16AddS,
                OperandGenerator::DefineSameAsInput(&raw mut g.base, node, 2),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2)
                        .base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd128Register(&raw mut g.base)];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
                this,
                kX64I32x4DotI8x16I7x16AddS,
                OperandGenerator::DefineSameAsInput(&raw mut g.base, node, 2),
                OperandGenerator::UseUniqueRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0)
                        .base,
                ),
                OperandGenerator::UseUniqueRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1)
                        .base,
                ),
                OperandGenerator::UseUniqueRegister(
                    &raw mut g.base,
                    OperationT::<Simd128TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2)
                        .base,
                ),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitI16x16DotI8x32I7x32S(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256BinopOp>(V_AnyOrNone::new_OpIndex(node));
        Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_ba32c(
            this,
            kX64I16x16DotI8x32I7x32S,
            OperandGenerator::DefineAsRegister(&raw mut g.base, node),
            OperandGenerator::UseUniqueRegister(&raw mut g.base, Simd256BinopOp::left(op)),
            OperandGenerator::UseRegister(&raw mut g.base, Simd256BinopOp::right(op)),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn VisitI32x8DotI8x32I7x32AddS(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<Simd256TernaryOp>(V_AnyOrNone::new_OpIndex(node));
        if CpuFeatures::IsSupported(AVX_VNNI) {
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
                this,
                kX64I32x8DotI8x32I7x32AddS,
                OperandGenerator::DefineSameAsInput(&raw mut g.base, node, 2),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1)
                        .base,
                ),
                OperandGenerator::UseRegister(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2)
                        .base,
                ),
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            );
        } else {
            let mut temps: [InstructionOperand; 1] = [OperandGenerator::TempSimd256Register(&raw mut g.base)];
            Self::compiler_Emit_u32_InstructionOperand_InstructionOperand_Instr_92c65(
                this,
                kX64I32x8DotI8x32I7x32AddS,
                OperandGenerator::DefineSameAsInput(&raw mut g.base, node, 2),
                OperandGenerator::UseUniqueRegister(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 0)
                        .base,
                ),
                OperandGenerator::UseUniqueRegister(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 1)
                        .base,
                ),
                OperandGenerator::UseUniqueRegister(
                    &raw mut g.base,
                    OperationT::<Simd256TernaryOp>::turboshaft_input_usize_const_53e29(&raw const (*op).base.base, 2)
                        .base,
                ),
                rt::len(&raw const temps),
                &raw mut temps as *mut InstructionOperand,
            );
        }
    }

    pub unsafe fn VisitSetStackPointer(this: *mut Self, node: OpIndex) {
        let mut g = X64OperandGenerator::new(this);
        let op = (*this).base.Cast::<SetStackPointerOp>(V_AnyOrNone::new_OpIndex(node));
        let mut input = OperandGenerator::UseAny(&raw mut g.base, SetStackPointerOp::value(op));
        Self::Emit_u32_usize_InstructionOperand_ptr_usize_Instruct(
            this,
            kArchSetStackPointer,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            1,
            &raw mut input,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        );
    }

    pub unsafe fn AddOutputToSelectContinuation(
        this: *mut Self,
        g: *mut OperandGenerator,
        first_input_index: i32,
        node: OpIndex,
    ) {
        ZoneVector::<InstructionOperand>::internal_push_back_T_ed28d(
            &raw mut (*this).continuation_outputs_,
            &mut if UseApxCmovcc() {
                OperandGenerator::DefineAsRegister(g, node)
            } else {
                OperandGenerator::DefineSameAsInput(g, node, first_input_index)
            },
        );
    }

    pub unsafe fn SupportedMachineOperatorFlags() -> EnumSet<MachineOperatorBuilder_Flag, usize> {
        let mut flags = op_or(MachineOperatorBuilder::kWord32ShiftIsSafe, MachineOperatorBuilder::kWord32Ctz)
            .base_op_or_Flag_const_01223(MachineOperatorBuilder::kWord64Ctz)
            .base_op_or_Flag_const_01223(MachineOperatorBuilder::kWord32Rol)
            .base_op_or_Flag_const_01223(MachineOperatorBuilder::kWord64Rol)
            .base_op_or_Flag_const_01223(MachineOperatorBuilder::kWord32Select)
            .base_op_or_Flag_const_01223(MachineOperatorBuilder::kWord64Select);
        if CpuFeatures::IsSupported(POPCNT) {
            EnumSet::<MachineOperatorBuilder_Flag, usize>::op_or_assign(
                &raw mut flags,
                op_or(MachineOperatorBuilder::kWord32Popcnt, MachineOperatorBuilder::kWord64Popcnt),
            );
        }
        if CpuFeatures::IsSupported(SSE4_1) {
            EnumSet::<MachineOperatorBuilder_Flag, usize>::op_or_assign(
                &raw mut flags,
                op_or(MachineOperatorBuilder::kFloat32RoundDown, MachineOperatorBuilder::kFloat64RoundDown)
                    .base_op_or_Flag_const_01223(MachineOperatorBuilder::kFloat32RoundUp)
                    .base_op_or_Flag_const_01223(MachineOperatorBuilder::kFloat64RoundUp)
                    .base_op_or_Flag_const_01223(MachineOperatorBuilder::kFloat32RoundTruncate)
                    .base_op_or_Flag_const_01223(MachineOperatorBuilder::kFloat64RoundTruncate)
                    .base_op_or_Flag_const_01223(MachineOperatorBuilder::kFloat32RoundTiesEven)
                    .base_op_or_Flag_const_01223(MachineOperatorBuilder::kFloat64RoundTiesEven),
            );
        }
        if CpuFeatures::IsSupported(F16C) {
            // TODO(wasm): Use native AVX10.1 instructions for the remaining vector f16
            // operations. F16C is still needed for their conversion-based lowering.
            EnumSet::<MachineOperatorBuilder_Flag, usize>::op_or_assign(
                &raw mut flags,
                op_or(MachineOperatorBuilder::kFloat16Arithmetic, MachineOperatorBuilder::kFloat16MemAccess),
            );
            if CpuFeatures::IsSupported(AVX) {
                EnumSet::<MachineOperatorBuilder_Flag, usize>::op_or_assign_Flag(
                    &raw mut flags,
                    MachineOperatorBuilder::kFloat16RawBitsConversion,
                );
            }
        }
        flags
    }

    pub unsafe fn AlignmentRequirements() -> MachineOperatorBuilder_AlignmentRequirements {
        MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport()
    }
}
