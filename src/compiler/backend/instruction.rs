// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction.cc, src/compiler/backend/instruction.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__algorithm::reverse::__Cr_reverse_T_T_54_e3b37;
use crate::lib::__hash_table::{__hash_const_iterator, __hash_node_baea};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__ostream::basic_ostream::{
    endl_i8_char_traits_i8, op_shl_StdoutStream_04b7, op_shl_StdoutStream_Instruction_0, op_shl_StdoutStream_a34a,
    op_shl_StdoutStream_f437, op_shl_i8_array_ref,
};
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair};
use crate::lib::__utility::swap::{__Cr_swap_T_T_41_242e7, __Cr_swap_T_T_41_4e003};
use crate::lib::iomanip::{op_shl_i8_char_traits_i8, setw};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_7a4cb, __hash_map_const_iterator, unordered_map_i32_Constant_58c4};
use crate::opaque::SharedFlagTag;
use crate::src::base::bit_field::{
    AccessModeField, AddressingModeField, ArchOpcodeField, BitField_BasicPolicy_35_1_usize,
    BitField_ExtendedPolicy_36_3_usize, BitField_ImmediateType_3_2_usize, BitField_Lifetime_39_1_usize,
    BitField_LocationKind_3_1_usize, BitField_MachineRepresentation_4_8_usize, BitField_SharedFlag_29_1,
    BitField_bool_30_1, BitField_bool_40_1_usize, BitField_i32_23_9, BitField_i32_41_6_usize, BitField_i32_47_3_usize,
    BitField_i32_50_3_usize, BitField_u32_0_3_usize, BitField_u32_3_32_usize, BitField_usize_0_8, BitField_usize_24_6,
    BitField_usize_3_61_usize, BitField_usize_8_16, FlagsConditionField, FlagsModeField, base_kShift_07636,
    base_kShift_148a0, base_kShift_185f4, base_kShift_20d63, base_kShift_26d4c, base_kShift_28f21, base_kShift_8e83e,
    base_kShift_ac8b2, base_kShift_c1c55, base_kShift_c9e3a, base_kShift_caed2, base_kShift_ef6c2, base_kShift_f0bc7,
    base_kShift_fd766,
};
use crate::src::base::enum_set::EnumSet;
use crate::src::base::iterator::DerefPtrIterator;
use crate::src::base::logging::{CmpEQImpl_usize_usize, CmpLTImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::{RoundUp_usize, base_bit_cast_T_144_2b5b3};
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::SmallVector_Block_ptr_4;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_Vector_02473;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{
    CanBeTaggedOrCompressedPointer, ElementSizeInPointers, IsAnyCompressed, IsFloatingPoint, MachineRepresentation,
    MachineType, RepresentationBit, machine_representation,
};
use crate::src::codegen::register_base::{
    RegisterBase, kNumRegisters, op_shl_Register_const_i8_ptr, op_shl_XMMRegister_const_i8_ptr,
    op_shl_YMMRegister_const_i8_ptr,
};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::reloc_info::{RelocInfo, RelocInfo_Mode};
use crate::src::codegen::source_position::SourcePosition;
use crate::src::codegen::x64::register_x64::{
    Register, RegisterName, RegisterName_XMMRegister, XMMRegister, YMMRegister, kFPAliasing,
};
use crate::src::common::globals::{CreateArgumentsType, DeoptimizeKind, aliasing_kind, op_shl_CreateArgumentsType};
use crate::src::compiler::backend::instruction_codes::{
    AddressingMode, ArchOpcode, FlagsCondition, FlagsMode, HasMemoryAccessMode, MemoryAccessMode, kAVXFloat32Add,
    kAVXFloat32Cmp, kAVXFloat32Div, kAVXFloat32Mul, kAVXFloat32Sub, kAVXFloat64Add, kAVXFloat64Cmp, kAVXFloat64Div,
    kAVXFloat64Mul, kAVXFloat64Sub, kArchAbortCSADcheck, kArchAtomicStoreSkippedWriteBarrier,
    kArchAtomicStoreWithWriteBarrier, kArchBinarySearchSwitch, kArchCallBuiltinPointer, kArchCallCFunction,
    kArchCallCodeObject, kArchCallJSFunction, kArchCallWasmFunction, kArchCallWasmFunctionIndirect, kArchComment,
    kArchDebugBreak, kArchDeoptimize, kArchFramePointer, kArchJmp, kArchLoadTrustedPointer, kArchNop,
    kArchParentFramePointer, kArchPause, kArchPrepareCallCFunction, kArchPrepareTailCall, kArchRestoreCallerRegisters,
    kArchRet, kArchRootPointer, kArchSaveCallerRegisters, kArchSetStackPointer, kArchStackCheckOffset,
    kArchStackPointer, kArchStackPointerGreaterThan, kArchStackSlot, kArchStoreSkippedWriteBarrier,
    kArchStoreTrustedSkippedWriteBarrier, kArchStoreTrustedWithWriteBarrier, kArchStoreWithWriteBarrier,
    kArchTableSwitch, kArchTailCallAddress, kArchTailCallCodeObject, kArchTailCallWasm, kArchTailCallWasmIndirect,
    kArchTrap, kArchTruncateDoubleToI, kAtomicAddInt16, kAtomicAddInt8, kAtomicAddUint16, kAtomicAddUint8,
    kAtomicAddWord32, kAtomicAndInt16, kAtomicAndInt8, kAtomicAndUint16, kAtomicAndUint8, kAtomicAndWord32,
    kAtomicCompareExchangeInt16, kAtomicCompareExchangeInt8, kAtomicCompareExchangeUint16, kAtomicCompareExchangeUint8,
    kAtomicCompareExchangeWithWriteBarrier, kAtomicCompareExchangeWord32, kAtomicExchangeInt16, kAtomicExchangeInt8,
    kAtomicExchangeUint16, kAtomicExchangeUint8, kAtomicExchangeWithWriteBarrier, kAtomicExchangeWord32,
    kAtomicLoadInt16, kAtomicLoadInt8, kAtomicLoadUint16, kAtomicLoadUint8, kAtomicLoadWord32, kAtomicOrInt16,
    kAtomicOrInt8, kAtomicOrUint16, kAtomicOrUint8, kAtomicOrWord32, kAtomicStoreWord16, kAtomicStoreWord32,
    kAtomicStoreWord8, kAtomicSubInt16, kAtomicSubInt8, kAtomicSubUint16, kAtomicSubUint8, kAtomicSubWord32,
    kAtomicXorInt16, kAtomicXorInt8, kAtomicXorUint16, kAtomicXorUint8, kAtomicXorWord32, kEqual, kFlags_branch,
    kFlags_conditional_branch, kFlags_conditional_trap, kFlags_deoptimize, kFlags_none, kFlags_select, kFlags_set,
    kFlags_trap, kFloatGreaterThan, kFloatGreaterThanOrEqual, kFloatGreaterThanOrEqualOrUnordered,
    kFloatGreaterThanOrUnordered, kFloatLessThan, kFloatLessThanOrEqual, kFloatLessThanOrEqualOrUnordered,
    kFloatLessThanOrUnordered, kIeee754Float64Acos, kIeee754Float64Acosh, kIeee754Float64Asin, kIeee754Float64Asinh,
    kIeee754Float64Atan, kIeee754Float64Atan2, kIeee754Float64Atanh, kIeee754Float64Cbrt, kIeee754Float64Cos,
    kIeee754Float64Cosh, kIeee754Float64Exp, kIeee754Float64Expm1, kIeee754Float64Log, kIeee754Float64Log10,
    kIeee754Float64Log1p, kIeee754Float64Log2, kIeee754Float64Pow, kIeee754Float64Sin, kIeee754Float64Sinh,
    kIeee754Float64Tan, kIeee754Float64Tanh, kIsNaN, kIsNotNaN, kMode_M1, kMode_M1I, kMode_M2, kMode_M2I, kMode_M4,
    kMode_M4I, kMode_M8, kMode_M8I, kMode_MCR, kMode_MCRI, kMode_MR, kMode_MR1, kMode_MR1I, kMode_MR2, kMode_MR2I,
    kMode_MR4, kMode_MR4I, kMode_MR8, kMode_MR8I, kMode_MRI, kMode_None, kMode_Root, kNegative, kNotEqual,
    kNotOverflow, kOverflow, kPositiveOrZero, kSSEFloat16RawBitsToFloat64, kSSEFloat32Add, kSSEFloat32Cmp,
    kSSEFloat32Div, kSSEFloat32Max, kSSEFloat32Min, kSSEFloat32Mul, kSSEFloat32Round, kSSEFloat32Sqrt, kSSEFloat32Sub,
    kSSEFloat32ToFloat64, kSSEFloat32ToInt32, kSSEFloat32ToInt64, kSSEFloat32ToUint32, kSSEFloat32ToUint64,
    kSSEFloat64Add, kSSEFloat64Cmp, kSSEFloat64Div, kSSEFloat64ExtractHighWord32, kSSEFloat64ExtractLowWord32,
    kSSEFloat64InsertHighWord32, kSSEFloat64InsertLowWord32, kSSEFloat64LoadLowWord32, kSSEFloat64Max, kSSEFloat64Min,
    kSSEFloat64Mod, kSSEFloat64Mul, kSSEFloat64Round, kSSEFloat64SilenceNaN, kSSEFloat64Sqrt, kSSEFloat64Sub,
    kSSEFloat64ToFloat16RawBits, kSSEFloat64ToFloat32, kSSEFloat64ToInt32, kSSEFloat64ToInt64, kSSEFloat64ToUint32,
    kSSEFloat64ToUint64, kSSEInt32ToFloat32, kSSEInt32ToFloat64, kSSEInt64ToFloat32, kSSEInt64ToFloat64,
    kSSEUint32ToFloat32, kSSEUint32ToFloat64, kSSEUint64ToFloat32, kSSEUint64ToFloat64, kSignedGreaterThan,
    kSignedGreaterThanOrEqual, kSignedLessThan, kSignedLessThanOrEqual, kUnorderedEqual, kUnorderedNotEqual,
    kUnsignedGreaterThan, kUnsignedGreaterThanOrEqual, kUnsignedLessThan, kUnsignedLessThanOrEqual, kX64Add,
    kX64Add128, kX64Add32, kX64Add64_3, kX64And, kX64And32, kX64BitcastDL, kX64BitcastFI, kX64BitcastIF, kX64BitcastLD,
    kX64Blendvpd, kX64Blendvps, kX64Bswap, kX64Bswap32, kX64Cmp, kX64Cmp16, kX64Cmp32, kX64Cmp8, kX64Cvttpd2dq,
    kX64Cvttps2dq, kX64Dec32, kX64ExtractF128, kX64F16x8DemoteF32x4Zero, kX64F16x8DemoteF64x2Zero, kX64F16x8Qfma,
    kX64F16x8Qfms, kX64F16x8Round, kX64F16x8SConvertI16x8, kX64F16x8UConvertI16x8, kX64F32x4DemoteF64x2Zero,
    kX64F32x4PromoteLowF16x8, kX64F32x4Qfma, kX64F32x4Qfms, kX64F32x4Round, kX64F32x4SConvertI32x4,
    kX64F32x4UConvertI32x4, kX64F32x8Pmax, kX64F32x8Pmin, kX64F32x8Qfma, kX64F32x8Qfms, kX64F32x8Round,
    kX64F32x8SConvertI32x8, kX64F32x8UConvertI32x8, kX64F64x2ConvertLowI32x4S, kX64F64x2ConvertLowI32x4U,
    kX64F64x2PromoteLowF32x4, kX64F64x2Qfma, kX64F64x2Qfms, kX64F64x2Round, kX64F64x4Pmax, kX64F64x4Pmin,
    kX64F64x4Qfma, kX64F64x4Qfms, kX64FAbs, kX64FAdd, kX64FDiv, kX64FEq, kX64FExtractLane, kX64FLe, kX64FLt, kX64FMax,
    kX64FMin, kX64FMul, kX64FNe, kX64FNeg, kX64FReplaceLane, kX64FSplat, kX64FSqrt, kX64FSub, kX64Float32Abs,
    kX64Float32Neg, kX64Float64Abs, kX64Float64Neg, kX64I16x16DotI8x32I7x32S, kX64I16x16ExtAddPairwiseI8x32S,
    kX64I16x16ExtAddPairwiseI8x32U, kX64I16x16ExtMulI8x16S, kX64I16x16ExtMulI8x16U, kX64I16x16SConvertI32x8,
    kX64I16x16SConvertI8x16, kX64I16x16UConvertI32x8, kX64I16x16UConvertI8x16, kX64I16x8DotI8x16I7x16S,
    kX64I16x8ExtAddPairwiseI8x16S, kX64I16x8ExtAddPairwiseI8x16U, kX64I16x8ExtMulHighI8x16S, kX64I16x8ExtMulHighI8x16U,
    kX64I16x8ExtMulLowI8x16S, kX64I16x8ExtMulLowI8x16U, kX64I16x8Q15MulRSatS, kX64I16x8RelaxedQ15MulRS,
    kX64I16x8SConvertF16x8, kX64I16x8SConvertI32x4, kX64I16x8SConvertI8x16High, kX64I16x8SConvertI8x16Low,
    kX64I16x8UConvertF16x8, kX64I16x8UConvertI32x4, kX64I16x8UConvertI8x16High, kX64I16x8UConvertI8x16Low,
    kX64I32X4ShiftZeroExtendI8x16, kX64I32x4DotI16x8S, kX64I32x4DotI8x16I7x16AddS, kX64I32x4ExtAddPairwiseI16x8S,
    kX64I32x4ExtAddPairwiseI16x8U, kX64I32x4ExtMulHighI16x8S, kX64I32x4ExtMulHighI16x8U, kX64I32x4ExtMulLowI16x8S,
    kX64I32x4ExtMulLowI16x8U, kX64I32x4SConvertF32x4, kX64I32x4SConvertI16x8High, kX64I32x4SConvertI16x8Low,
    kX64I32x4TruncF32x4U, kX64I32x4TruncF64x2UZero, kX64I32x4TruncSatF64x2SZero, kX64I32x4TruncSatF64x2UZero,
    kX64I32x4UConvertF32x4, kX64I32x4UConvertI16x8High, kX64I32x4UConvertI16x8Low, kX64I32x8DotI16x16S,
    kX64I32x8DotI8x32I7x32AddS, kX64I32x8ExtAddPairwiseI16x16S, kX64I32x8ExtAddPairwiseI16x16U, kX64I32x8ExtMulI16x8S,
    kX64I32x8ExtMulI16x8U, kX64I32x8SConvertF32x8, kX64I32x8SConvertI16x8, kX64I32x8TruncF32x8U,
    kX64I32x8UConvertF32x8, kX64I32x8UConvertI16x8, kX64I64x2ExtMulHighI32x4S, kX64I64x2ExtMulHighI32x4U,
    kX64I64x2ExtMulLowI32x4S, kX64I64x2ExtMulLowI32x4U, kX64I64x2SConvertI32x4High, kX64I64x2SConvertI32x4Low,
    kX64I64x2UConvertI32x4High, kX64I64x2UConvertI32x4Low, kX64I64x4ExtMulI32x4S, kX64I64x4ExtMulI32x4U,
    kX64I64x4SConvertI32x4, kX64I64x4UConvertI32x4, kX64I8x16Popcnt, kX64I8x16SConvertI16x8, kX64I8x16Shuffle,
    kX64I8x16Swizzle, kX64I8x16UConvertI16x8, kX64I8x32SConvertI16x16, kX64I8x32UConvertI16x16, kX64IAbs, kX64IAdd,
    kX64IAddSatS, kX64IAddSatU, kX64IAllTrue, kX64IBitMask, kX64IEq, kX64IExtractLane, kX64IExtractLaneS, kX64IGeS,
    kX64IGeU, kX64IGtS, kX64IGtU, kX64IMaxS, kX64IMaxU, kX64IMinS, kX64IMinU, kX64IMul, kX64INe, kX64INeg,
    kX64IRoundingAverageU, kX64IShl, kX64IShrS, kX64IShrU, kX64ISplat, kX64ISub, kX64ISubSatS, kX64ISubSatU, kX64Idiv,
    kX64Idiv32, kX64Imul, kX64Imul32, kX64ImulHigh32, kX64ImulWide, kX64Inc32, kX64InsertI128, kX64LFence, kX64Lea,
    kX64Lea32, kX64Lzcnt, kX64Lzcnt32, kX64MFence, kX64Maxpd, kX64Maxph, kX64Maxps, kX64Minpd, kX64Minph, kX64Minps,
    kX64Movb, kX64Movdqu, kX64Movdqu256, kX64Movl, kX64Movq, kX64MovqCompressTagged, kX64MovqDecodeSandboxedPointer,
    kX64MovqDecompressProtected, kX64MovqDecompressTagged, kX64MovqDecompressTaggedSigned,
    kX64MovqEncodeSandboxedPointer, kX64MovqStoreTrustedPointer, kX64Movsd, kX64Movsh, kX64Movss, kX64Movsxbl,
    kX64Movsxbq, kX64Movsxlq, kX64Movsxwl, kX64Movsxwq, kX64Movw, kX64Movzxbl, kX64Movzxbq, kX64Movzxwl, kX64Movzxwq,
    kX64Neg, kX64Neg32, kX64Not, kX64Not32, kX64Or, kX64Or32, kX64Pblendvb, kX64Peek, kX64Pextrb, kX64Pextrw,
    kX64Pinsrb, kX64Pinsrd, kX64Pinsrq, kX64Pinsrw, kX64Poke, kX64Popcnt, kX64Popcnt32, kX64Push, kX64Rol, kX64Rol32,
    kX64Ror, kX64Ror32, kX64S128Const, kX64S128Load16Splat, kX64S128Load16x4S, kX64S128Load16x4U, kX64S128Load32Splat,
    kX64S128Load32x2S, kX64S128Load32x2U, kX64S128Load64Splat, kX64S128Load8Splat, kX64S128Load8x8S, kX64S128Load8x8U,
    kX64S128Store32Lane, kX64S128Store64Lane, kX64S16x8Blend, kX64S16x8Dup, kX64S16x8HalfShuffle1,
    kX64S16x8HalfShuffle2, kX64S16x8UnpackHigh, kX64S16x8UnpackLow, kX64S16x8UnzipHigh, kX64S16x8UnzipLow,
    kX64S256Const, kX64S256Load16Splat, kX64S256Load16x8S, kX64S256Load16x8U, kX64S256Load32Splat, kX64S256Load32x4S,
    kX64S256Load32x4U, kX64S256Load64Splat, kX64S256Load8Splat, kX64S256Load8x16S, kX64S256Load8x16U, kX64S256Load8x8U,
    kX64S32x4Rotate, kX64S32x4Shuffle, kX64S32x4Swizzle, kX64S32x4UnpackHigh, kX64S32x4UnpackLow, kX64S32x8UnpackHigh,
    kX64S32x8UnpackLow, kX64S64x2UnpackHigh, kX64S64x2UnpackLow, kX64S8x16Alignr, kX64S8x16Dup, kX64S8x16TransposeHigh,
    kX64S8x16TransposeLow, kX64S8x16UnpackHigh, kX64S8x16UnpackLow, kX64S8x16UnzipHigh, kX64S8x16UnzipLow,
    kX64S8x2Reverse, kX64S8x4Reverse, kX64S8x8Reverse, kX64SAllOnes, kX64SAnd, kX64SAndNot, kX64SNot, kX64SOr,
    kX64SSelect, kX64SXor, kX64SZero, kX64Sar, kX64Sar32, kX64Shl, kX64Shl32, kX64Shr, kX64Shr32, kX64Shufps, kX64Sub,
    kX64Sub128, kX64Sub32, kX64Test, kX64Test16, kX64Test32, kX64Test8, kX64TraceInstruction, kX64Tzcnt, kX64Tzcnt32,
    kX64Udiv, kX64Udiv32, kX64UmulHigh32, kX64UmulWide, kX64V128AnyTrue, kX64Vpshufd, kX64Word64AtomicAddUint64,
    kX64Word64AtomicAndUint64, kX64Word64AtomicCompareExchangeUint64, kX64Word64AtomicExchangeUint64,
    kX64Word64AtomicOrUint64, kX64Word64AtomicStoreWord64, kX64Word64AtomicSubUint64, kX64Word64AtomicXorUint64,
    kX64Xor, kX64Xor32,
};
use crate::src::compiler::common_operator::RelocatablePtrConstantInfo;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::frame_states::{
    FrameStateFunctionInfo, FrameStateType, OutputFrameStateCombine, frame_state_type,
};
use crate::src::compiler::linkage::{CallDescriptor, CallDescriptor_Flag};
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::turboshaft::graph::{Block, Graph, RandomAccessStackDominatorNode_Block, block_custom_data_kind};
use crate::src::compiler::turboshaft::loop_finder::LoopFinder;
use crate::src::compiler::turboshaft::operations::{CatchBlockBeginOp, Operation, OperationT, SuccessorBlocks};
use crate::src::copies::base::logging::{CmpGEImpl_i32_i32, CmpLTImpl_usize_i32, CmpNEImpl_i32_i32};
use crate::src::copies::lib::__algorithm::none_of::none_of_RpoNumber_ptr_Lambda;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::frames::{
    BuiltinContinuationFrameInfo, ConstructStubFrameInfo, FastConstructStubFrameInfo, UnoptimizedFrameInfo,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::code::Code;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Brief;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::utils::bit_vector::BitVector;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::ostreams::StdoutStream;
use crate::src::utils::utils::BytecodeOffset;
use crate::src::wasm::value_type::{CanonicalSig, WasmReturnTypeFromSignature};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ConstantMap, ZoneAbslFlatHashMap_ae9c, ZoneVector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEq_Eq, HashEq_Hash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755, raw_hash_set_026a,
    raw_hash_set_026a_const_iterator,
};
use rt::offset_of;

pub static GetRegConfig: rt::Global<Option<unsafe fn() -> *const RegisterConfiguration>> =
    rt::Global::new(Some(RegisterConfiguration::Default_));

pub unsafe fn CommuteFlagsCondition(condition: FlagsCondition) -> FlagsCondition {
    match condition {
        kSignedLessThan => return kSignedGreaterThan,
        kSignedGreaterThanOrEqual => return kSignedLessThanOrEqual,
        kSignedLessThanOrEqual => return kSignedGreaterThanOrEqual,
        kSignedGreaterThan => return kSignedLessThan,
        kUnsignedLessThan => return kUnsignedGreaterThan,
        kUnsignedGreaterThanOrEqual => return kUnsignedLessThanOrEqual,
        kUnsignedLessThanOrEqual => return kUnsignedGreaterThanOrEqual,
        kUnsignedGreaterThan => return kUnsignedLessThan,
        kFloatLessThanOrUnordered => return kFloatGreaterThanOrUnordered,
        kFloatGreaterThanOrEqual => return kFloatLessThanOrEqual,
        kFloatLessThanOrEqual => return kFloatGreaterThanOrEqual,
        kFloatGreaterThanOrUnordered => return kFloatLessThanOrUnordered,
        kFloatLessThan => return kFloatGreaterThan,
        kFloatGreaterThanOrEqualOrUnordered => return kFloatLessThanOrEqualOrUnordered,
        kFloatLessThanOrEqualOrUnordered => return kFloatGreaterThanOrEqualOrUnordered,
        kFloatGreaterThan => return kFloatLessThan,
        kPositiveOrZero | kNegative => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        kEqual | kNotEqual | kOverflow | kNotOverflow | kUnorderedEqual | kUnorderedNotEqual | kIsNaN | kIsNotNaN => {
            return condition;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl InstructionOperand {
    pub unsafe fn InterferesWithSlow(this: *const Self, other: *const Self) -> bool {
        if kFPAliasing == aliasing_kind::kCombine && Self::IsFPRegister(this) && Self::IsFPRegister(other) {
            let loc = LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this);
            let other_loc = LocationOperand::cast_InstructionOperand_ref(other);
            let rep = (*loc).representation();
            let other_rep = other_loc.representation();
            if rep == other_rep {
                return Self::EqualsCanonicalized(this, other);
            }
            // FP register-register interference.
            return RegisterConfiguration::AreAliases(
                rt::known(*GetRegConfig.p())(),
                rep,
                (*loc).register_code(),
                other_rep,
                other_loc.register_code(),
            );
        }
        if Self::IsAnyStackSlot(this) && Self::IsAnyStackSlot(other) {
            // Complex multi-slot operand interference:
            // - slots of different FP reps can alias because the gap resolver may break
            //   a move into 2 or 4 equivalent smaller moves,
            // - stack layout can be rearranged for tail calls.
            let loc = LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this);
            let other_loc = LocationOperand::cast_InstructionOperand_ref(other);
            let index_hi = (*loc).index();
            let index_lo = index_hi.wrapping_sub((*loc).NumStackSlots()).wrapping_add(1);
            let other_index_hi = other_loc.index();
            let other_index_lo = other_index_hi.wrapping_sub(other_loc.NumStackSlots()).wrapping_add(1);
            return other_index_hi >= index_lo && index_hi >= other_index_lo;
        }
        false
    }
}

impl LocationOperand {
    /// Return true if the locations can be moved to one another.
    pub unsafe fn IsCompatible(this: *mut Self, op: *mut Self) -> bool {
        if InstructionOperand::IsRegister(this as *const InstructionOperand)
            || InstructionOperand::IsStackSlot(this as *const InstructionOperand)
        {
            InstructionOperand::IsRegister(op as *const InstructionOperand)
                || InstructionOperand::IsStackSlot(op as *const InstructionOperand)
        } else if kFPAliasing != aliasing_kind::kCombine {
            // A backend may choose to generate the same instruction sequence regardless
            // of the FP representation. As a result, we can relax the compatibility and
            // allow a Double to be moved in a Float for example. However, this is only
            // allowed if registers do not overlap.
            (InstructionOperand::IsFPRegister(this as *const InstructionOperand)
                || InstructionOperand::IsFPStackSlot(this as *const InstructionOperand))
                && (InstructionOperand::IsFPRegister(op as *const InstructionOperand)
                    || InstructionOperand::IsFPStackSlot(op as *const InstructionOperand))
        } else if InstructionOperand::IsFloatRegister(this as *const InstructionOperand)
            || InstructionOperand::IsFloatStackSlot(this as *const InstructionOperand)
        {
            InstructionOperand::IsFloatRegister(op as *const InstructionOperand)
                || InstructionOperand::IsFloatStackSlot(op as *const InstructionOperand)
        } else if InstructionOperand::IsDoubleRegister(this as *const InstructionOperand)
            || InstructionOperand::IsDoubleStackSlot(this as *const InstructionOperand)
        {
            InstructionOperand::IsDoubleRegister(op as *const InstructionOperand)
                || InstructionOperand::IsDoubleStackSlot(op as *const InstructionOperand)
        } else {
            (InstructionOperand::IsSimd128Register(this as *const InstructionOperand)
                || InstructionOperand::IsSimd128StackSlot(this as *const InstructionOperand))
                && (InstructionOperand::IsSimd128Register(op as *const InstructionOperand)
                    || InstructionOperand::IsSimd128StackSlot(op as *const InstructionOperand))
        }
    }
}

impl InstructionOperand {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn Print(this: *const Self) {
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_a34a(t_1.live(), this) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
}

pub unsafe fn op_shl_InstructionOperand_ref(os: *mut ostream, op: *const InstructionOperand) -> *mut ostream {
    match (*op).kind() {
        InstructionOperand::UNALLOCATED => {
            let unalloc = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(op);
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"v".as_ptr()), (*unalloc).virtual_register());
            if (*unalloc).basic_policy() == UnallocatedOperand::FIXED_SLOT {
                return op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"(=".as_ptr()),
                        (*unalloc).fixed_slot_index(),
                    ),
                    c"S)".as_ptr(),
                );
            }
            match (*unalloc).extended_policy() {
                UnallocatedOperand::NONE => return os,
                UnallocatedOperand::FIXED_REGISTER => {
                    return op_shl_char_traits_i8_i8_ptr(
                        op_shl_Register_const_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"(=".as_ptr()),
                            RegisterBase::<Register>::internal_from_code_i8_468cf(
                                (*unalloc).fixed_register_index() as i8
                            ),
                        ),
                        c")".as_ptr(),
                    );
                }
                UnallocatedOperand::FIXED_FP_REGISTER => {
                    return op_shl_char_traits_i8_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_char_traits_i8_i8_ptr(os, c"(=".as_ptr()),
                            if InstructionOperand::IsSimd128Register(unalloc as *const InstructionOperand) {
                                RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                                    (*unalloc).fixed_register_index() as i8,
                                ))
                            } else {
                                RegisterName_XMMRegister(RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(
                                    (*unalloc).fixed_register_index() as i8,
                                ))
                            },
                        ),
                        c")".as_ptr(),
                    );
                }
                UnallocatedOperand::MUST_HAVE_REGISTER => return op_shl_char_traits_i8_i8_ptr(os, c"(R)".as_ptr()),
                UnallocatedOperand::MUST_HAVE_SLOT => return op_shl_char_traits_i8_i8_ptr(os, c"(S)".as_ptr()),
                UnallocatedOperand::SAME_AS_INPUT => {
                    return op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr()), (*unalloc).input_index()),
                        c")".as_ptr(),
                    );
                }
                UnallocatedOperand::REGISTER_OR_SLOT => return op_shl_char_traits_i8_i8_ptr(os, c"(-)".as_ptr()),
                UnallocatedOperand::REGISTER_OR_SLOT_OR_CONSTANT => {
                    return op_shl_char_traits_i8_i8_ptr(os, c"(*)".as_ptr());
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        InstructionOperand::CONSTANT => {
            return op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(os, c"[constant:v".as_ptr()),
                    ConstantOperand::cast_InstructionOperand_ref(op).virtual_register(),
                ),
                c"]".as_ptr(),
            );
        }
        InstructionOperand::IMMEDIATE => {
            let imm = ImmediateOperand::cast_InstructionOperand_ref(op);
            match imm.type_() {
                ImmediateOperand::INLINE_INT32 => {
                    return ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()),
                        imm.inline_int32_value(),
                    );
                }
                ImmediateOperand::INLINE_INT64 => {
                    return ostream::op_shl_isize(
                        op_shl_char_traits_i8_i8_ptr(os, c"#".as_ptr()),
                        imm.inline_int64_value(),
                    );
                }
                ImmediateOperand::INDEXED_RPO => {
                    return op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"[rpo_immediate:".as_ptr()),
                            imm.indexed_value(),
                        ),
                        c"]".as_ptr(),
                    );
                }
                ImmediateOperand::INDEXED_IMM => {
                    return op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"[immediate:".as_ptr()),
                            imm.indexed_value(),
                        ),
                        c"]".as_ptr(),
                    );
                }
                _ => {}
            }
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        InstructionOperand::PENDING => {
            return op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_void_ptr(
                    op_shl_char_traits_i8_i8_ptr(os, c"[pending: ".as_ptr()),
                    PendingOperand::cast(op).next() as *const rt::c_void,
                ),
                c"]".as_ptr(),
            );
        }
        InstructionOperand::ALLOCATED => {
            let allocated = LocationOperand::cast_InstructionOperand_ref(op);
            if InstructionOperand::IsStackSlot(op) {
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"[stack:".as_ptr()), allocated.index());
            } else if InstructionOperand::IsFPStackSlot(op) {
                ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"[fp_stack:".as_ptr()), allocated.index());
            } else if InstructionOperand::IsRegister(op) {
                let name: *const i8 = if allocated.register_code() < kNumRegisters as i32 {
                    RegisterName(RegisterBase::<Register>::internal_from_code_i8_468cf(allocated.register_code() as i8))
                } else {
                    RegisterBase::<Register>::GetSpecialRegisterName(allocated.register_code())
                };
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()), name),
                    c"|R".as_ptr(),
                );
            } else if InstructionOperand::IsDoubleRegister(op) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_XMMRegister_const_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(allocated.register_code() as i8),
                    ),
                    c"|R".as_ptr(),
                );
            } else if InstructionOperand::IsFloatRegister(op) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_XMMRegister_const_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(allocated.register_code() as i8),
                    ),
                    c"|R".as_ptr(),
                );
            } else if InstructionOperand::IsSimd256Register(op) {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_YMMRegister_const_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                        YMMRegister::from_code(allocated.register_code()),
                    ),
                    c"|R".as_ptr(),
                );
            } else {
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_XMMRegister_const_i8_ptr(
                        op_shl_char_traits_i8_i8_ptr(os, c"[".as_ptr()),
                        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(allocated.register_code() as i8),
                    ),
                    c"|R".as_ptr(),
                );
            }
            match allocated.representation() {
                machine_representation::kNone => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|-".as_ptr());
                }
                machine_representation::kBit => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|b".as_ptr());
                }
                machine_representation::kWord8 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|w8".as_ptr());
                }
                machine_representation::kWord16 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|w16".as_ptr());
                }
                machine_representation::kWord32 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|w32".as_ptr());
                }
                machine_representation::kWord64 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|w64".as_ptr());
                }
                machine_representation::kFloat16 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|f16".as_ptr());
                }
                machine_representation::kFloat32 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|f32".as_ptr());
                }
                machine_representation::kFloat64 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|f64".as_ptr());
                }
                machine_representation::kSimd128 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|s128".as_ptr());
                }
                machine_representation::kSimd256 => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|s256".as_ptr());
                }
                machine_representation::kTaggedSigned => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|ts".as_ptr());
                }
                machine_representation::kTaggedPointer => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|tp".as_ptr());
                }
                machine_representation::kTagged => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|t".as_ptr());
                }
                machine_representation::kCompressedPointer => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|cp".as_ptr());
                }
                machine_representation::kCompressed => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|c".as_ptr());
                }
                machine_representation::kProtectedPointer => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|pp".as_ptr());
                }
                machine_representation::kTrustedPointer => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|ip".as_ptr());
                }
                machine_representation::kSandboxedPointer => {
                    op_shl_char_traits_i8_i8_ptr(os, c"|sb".as_ptr());
                }
                machine_representation::kMapWord | machine_representation::kFloat16RawBits => {
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            return op_shl_char_traits_i8_i8_ptr(os, c"]".as_ptr());
        }
        InstructionOperand::INVALID => return op_shl_char_traits_i8_i8_ptr(os, c"(x)".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl MoveOperands {
    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn Print(this: *const Self) {
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_a34a(
                    op_shl_i8_array_ref::<StdoutStream, 4>(
                        op_shl_StdoutStream_a34a(t_1.live(), Self::destination_const(this)),
                        c" = ".as_ptr() as *const [i8; 4],
                    ),
                    Self::source_const(this),
                ) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
}

pub unsafe fn op_shl_MoveOperands_ref(os: *mut ostream, mo: *const MoveOperands) -> *mut ostream {
    op_shl_InstructionOperand_ref(os, MoveOperands::destination_const(mo));
    if !InstructionOperand::Equals(MoveOperands::source_const(mo), MoveOperands::destination_const(mo)) {
        op_shl_InstructionOperand_ref(
            op_shl_char_traits_i8_i8_ptr(os, c" = ".as_ptr()),
            MoveOperands::source_const(mo),
        );
    }
    os
}

impl ParallelMove {
    pub unsafe fn IsRedundant(this: *const Self) -> bool {
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_const(this as *const ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_const(this as *const ZoneVector<*mut MoveOperands>),
        ) {
            if !MoveOperands::IsRedundant(move_) {
                return false;
            }
        }
        true
    }

    /// Prepare this ParallelMove to insert move as if it happened in a subsequent
    /// ParallelMove.  move->source() may be changed.  Any MoveOperands added to
    /// to_eliminate must be Eliminated.
    pub unsafe fn PrepareInsertAfter(
        this: *const Self,
        move_: *mut MoveOperands,
        to_eliminate: *mut ZoneVector<*mut MoveOperands>,
    ) {
        if MoveOperands::IsRedundant(move_) {
            return;
        }
        let no_aliasing = !InstructionOperand::HasComplexAliasing(MoveOperands::destination(move_));
        let mut replacement: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        let mut eliminated: *mut MoveOperands = std::ptr::null_mut::<MoveOperands>();
        for curr in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_const(this as *const ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_const(this as *const ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsEliminated(curr) {
                continue;
            }
            if InstructionOperand::EqualsCanonicalized(MoveOperands::destination(curr), MoveOperands::source(move_)) {
                // We must replace move's source with curr's destination in order to
                // insert it into this ParallelMove.
                replacement = curr;
                if no_aliasing && !eliminated.is_null() {
                    break;
                }
            }
            // Not `else if`: a multi-slot stack operand can both match `move`'s source
            // and interfere with `move`'s destination if `move` shifts it by a partial
            // width (e.g., `[fp_stack:2|s128] = [fp_stack:1|s128]` overlaps on slot 1).
            if InstructionOperand::InterferesWith(MoveOperands::destination(curr), MoveOperands::destination(move_)) {
                // We can eliminate curr, since move overwrites at least a part of its
                // destination, implying its value is no longer live.
                eliminated = curr;
                ZoneVector::<*mut MoveOperands>::internal_push_back_T_8c5cf(to_eliminate, &raw const curr);
                if no_aliasing && !replacement.is_null() {
                    break;
                }
            }
        }
        if !replacement.is_null() {
            MoveOperands::set_source(move_, *MoveOperands::source(replacement));
        }
    }

    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        if ZoneVector::<*mut MoveOperands>::size(this as *const ZoneVector<*mut MoveOperands>)
            != ZoneVector::<*mut MoveOperands>::size(that as *const ZoneVector<*mut MoveOperands>)
        {
            return false;
        }
        for i in 0..ZoneVector::<*mut MoveOperands>::size(this as *const ZoneVector<*mut MoveOperands>) {
            if !MoveOperands::Equals(
                *ZoneVector::<*mut MoveOperands>::op_index_const(this as *const ZoneVector<*mut MoveOperands>, i),
                *ZoneVector::<*mut MoveOperands>::op_index_const(that as *const ZoneVector<*mut MoveOperands>, i),
            ) {
                return false;
            }
        }
        true
    }

    /// Eliminate all the MoveOperands in this ParallelMove.
    pub unsafe fn Eliminate(this: *mut Self) {
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(this as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(this as *mut ZoneVector<*mut MoveOperands>),
        ) {
            MoveOperands::Eliminate(move_);
        }
    }
}

impl Instruction {
    pub unsafe fn ctor(this: *mut Self, opcode: u32) {
        (*this).opcode_ = opcode;
        (*this).bit_field_ = BitField_usize_0_8::base_encode_usize_c0885::<
            { BitField_usize_0_8::base_kMax_446dd },
            { base_kShift_185f4 },
        >(0) | BitField_usize_8_16::base_encode_usize_c0885::<
            { BitField_usize_8_16::base_kMax_ea57f },
            { base_kShift_20d63 },
        >(0) | BitField_usize_24_6::base_encode_usize_c0885::<
            { BitField_usize_24_6::base_kMax_b4041 },
            { base_kShift_caed2 },
        >(0) | BitField_bool_30_1::base_encode_bool_2f93b::<{ base_kShift_ef6c2 }>(false);
        (*this).reference_map_ = std::ptr::null_mut::<ReferenceMap>();
        (*this).block_ = std::ptr::null_mut::<InstructionBlock>();
        rt::construct_array(
            &raw mut (*this).operands_ as *mut InstructionOperand,
            rt::len(&raw const (*this).operands_),
            |e_1| *e_1 = InstructionOperand::new(),
        );
        (*this).parallel_moves_[0] = std::ptr::null_mut::<ParallelMove>();
        (*this).parallel_moves_[1] = std::ptr::null_mut::<ParallelMove>();
        // PendingOperands are required to be 8 byte aligned.
        const { assert!(offset_of!(Self, operands_) % 8 == 0) };
    }

    pub unsafe fn ctor_usize(
        this: *mut Self,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) {
        (*this).opcode_ = opcode;
        (*this).bit_field_ = BitField_usize_0_8::base_encode_usize_c0885::<
            { BitField_usize_0_8::base_kMax_446dd },
            { base_kShift_185f4 },
        >(output_count)
            | BitField_usize_8_16::base_encode_usize_c0885::<
                { BitField_usize_8_16::base_kMax_ea57f },
                { base_kShift_20d63 },
            >(input_count)
            | BitField_usize_24_6::base_encode_usize_c0885::<
                { BitField_usize_24_6::base_kMax_b4041 },
                { base_kShift_caed2 },
            >(temp_count)
            | BitField_bool_30_1::base_encode_bool_2f93b::<{ base_kShift_ef6c2 }>(false);
        (*this).reference_map_ = std::ptr::null_mut::<ReferenceMap>();
        (*this).block_ = std::ptr::null_mut::<InstructionBlock>();
        rt::construct_array(
            &raw mut (*this).operands_ as *mut InstructionOperand,
            rt::len(&raw const (*this).operands_),
            |e_1| *e_1 = InstructionOperand::new(),
        );
        (*this).parallel_moves_[0] = std::ptr::null_mut::<ParallelMove>();
        (*this).parallel_moves_[1] = std::ptr::null_mut::<ParallelMove>();
        let mut offset: usize = 0;
        for i in 0..output_count {
            *(&raw mut (*this).operands_ as *mut InstructionOperand).add(offset) = *outputs.add(i);
            offset = offset.wrapping_add(1);
        }
        for i in 0..input_count {
            *(&raw mut (*this).operands_ as *mut InstructionOperand).add(offset) = *inputs.add(i);
            offset = offset.wrapping_add(1);
        }
        for i in 0..temp_count {
            *(&raw mut (*this).operands_ as *mut InstructionOperand).add(offset) = *temps.add(i);
            offset = offset.wrapping_add(1);
        }
    }

    pub unsafe fn AreMovesRedundant(this: *const Self) -> bool {
        let mut i = Self::FIRST_GAP_POSITION as i32;
        while i <= Self::LAST_GAP_POSITION as i32 {
            if !(*(&raw const (*this).parallel_moves_ as *const *mut ParallelMove).offset(i as isize)).is_null()
                && !ParallelMove::IsRedundant(
                    *(&raw const (*this).parallel_moves_ as *const *mut ParallelMove).offset(i as isize),
                )
            {
                return false;
            }
            i = i.wrapping_add(1);
        }
        true
    }

    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn Print(this: *const Self) {
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_Instruction_0(t_1.live(), this) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
}

pub unsafe fn op_shl_ParallelMove_ref(os: *mut ostream, pm: *const ParallelMove) -> *mut ostream {
    let mut delimiter: *const i8 = rt::EMPTY.as_ptr();
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(pm as *const ZoneVector<*mut MoveOperands>),
        ZoneVector::<*mut MoveOperands>::end_const(pm as *const ZoneVector<*mut MoveOperands>),
    ) {
        if MoveOperands::IsEliminated(move_) {
            continue;
        }
        op_shl_MoveOperands_ref(op_shl_char_traits_i8_i8_ptr(os, delimiter), move_);
        delimiter = c"; ".as_ptr();
    }
    os
}

impl ReferenceMap {
    pub unsafe fn RecordReference(this: *mut Self, op: *const AllocatedOperand) {
        // Do not record arguments as pointers.
        if InstructionOperand::IsStackSlot(&raw const (*op).base.base)
            && LocationOperand::cast_InstructionOperand_ref(&raw const (*op).base.base).index() < 0
        {
            return;
        }
        ZoneVector::<InstructionOperand>::internal_push_back_T_8c5cf(
            &raw mut (*this).reference_operands_,
            &raw const (*op).base.base,
        );
    }
}

pub unsafe fn op_shl_ReferenceMap_ref(os: *mut ostream, pm: *const ReferenceMap) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"{".as_ptr());
    let mut separator: *const i8 = rt::EMPTY.as_ptr();
    for op in rt::each(
        ZoneVector::<InstructionOperand>::begin_const(&raw const (*pm).reference_operands_),
        ZoneVector::<InstructionOperand>::end_const(&raw const (*pm).reference_operands_),
    ) {
        op_shl_InstructionOperand_ref(op_shl_char_traits_i8_i8_ptr(os, separator), op);
        separator = c";".as_ptr();
    }
    op_shl_char_traits_i8_i8_ptr(os, c"}".as_ptr())
}

pub unsafe fn op_shl_ArchOpcode_ref(os: *mut ostream, ao: *const ArchOpcode) -> *mut ostream {
    match *ao {
        kArchTailCallCodeObject => return op_shl_char_traits_i8_i8_ptr(os, c"ArchTailCallCodeObject".as_ptr()),
        kArchTailCallAddress => return op_shl_char_traits_i8_i8_ptr(os, c"ArchTailCallAddress".as_ptr()),
        kArchTailCallWasm => return op_shl_char_traits_i8_i8_ptr(os, c"ArchTailCallWasm".as_ptr()),
        kArchTailCallWasmIndirect => return op_shl_char_traits_i8_i8_ptr(os, c"ArchTailCallWasmIndirect".as_ptr()),
        kArchCallCodeObject => return op_shl_char_traits_i8_i8_ptr(os, c"ArchCallCodeObject".as_ptr()),
        kArchCallJSFunction => return op_shl_char_traits_i8_i8_ptr(os, c"ArchCallJSFunction".as_ptr()),
        kArchCallWasmFunction => return op_shl_char_traits_i8_i8_ptr(os, c"ArchCallWasmFunction".as_ptr()),
        kArchCallWasmFunctionIndirect => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArchCallWasmFunctionIndirect".as_ptr());
        }
        kArchCallCFunction => return op_shl_char_traits_i8_i8_ptr(os, c"ArchCallCFunction".as_ptr()),
        kArchCallBuiltinPointer => return op_shl_char_traits_i8_i8_ptr(os, c"ArchCallBuiltinPointer".as_ptr()),
        kArchPrepareCallCFunction => return op_shl_char_traits_i8_i8_ptr(os, c"ArchPrepareCallCFunction".as_ptr()),
        kArchSaveCallerRegisters => return op_shl_char_traits_i8_i8_ptr(os, c"ArchSaveCallerRegisters".as_ptr()),
        kArchRestoreCallerRegisters => return op_shl_char_traits_i8_i8_ptr(os, c"ArchRestoreCallerRegisters".as_ptr()),
        kArchPrepareTailCall => return op_shl_char_traits_i8_i8_ptr(os, c"ArchPrepareTailCall".as_ptr()),
        kArchJmp => return op_shl_char_traits_i8_i8_ptr(os, c"ArchJmp".as_ptr()),
        kArchBinarySearchSwitch => return op_shl_char_traits_i8_i8_ptr(os, c"ArchBinarySearchSwitch".as_ptr()),
        kArchTableSwitch => return op_shl_char_traits_i8_i8_ptr(os, c"ArchTableSwitch".as_ptr()),
        kArchNop => return op_shl_char_traits_i8_i8_ptr(os, c"ArchNop".as_ptr()),
        kArchPause => return op_shl_char_traits_i8_i8_ptr(os, c"ArchPause".as_ptr()),
        kArchAbortCSADcheck => return op_shl_char_traits_i8_i8_ptr(os, c"ArchAbortCSADcheck".as_ptr()),
        kArchDebugBreak => return op_shl_char_traits_i8_i8_ptr(os, c"ArchDebugBreak".as_ptr()),
        kArchComment => return op_shl_char_traits_i8_i8_ptr(os, c"ArchComment".as_ptr()),
        kArchDeoptimize => return op_shl_char_traits_i8_i8_ptr(os, c"ArchDeoptimize".as_ptr()),
        kArchTrap => return op_shl_char_traits_i8_i8_ptr(os, c"ArchTrap".as_ptr()),
        kArchRet => return op_shl_char_traits_i8_i8_ptr(os, c"ArchRet".as_ptr()),
        kArchFramePointer => return op_shl_char_traits_i8_i8_ptr(os, c"ArchFramePointer".as_ptr()),
        kArchRootPointer => return op_shl_char_traits_i8_i8_ptr(os, c"ArchRootPointer".as_ptr()),
        kArchStackPointer => return op_shl_char_traits_i8_i8_ptr(os, c"ArchStackPointer".as_ptr()),
        kArchSetStackPointer => return op_shl_char_traits_i8_i8_ptr(os, c"ArchSetStackPointer".as_ptr()),
        kArchParentFramePointer => return op_shl_char_traits_i8_i8_ptr(os, c"ArchParentFramePointer".as_ptr()),
        kArchTruncateDoubleToI => return op_shl_char_traits_i8_i8_ptr(os, c"ArchTruncateDoubleToI".as_ptr()),
        kArchStackSlot => return op_shl_char_traits_i8_i8_ptr(os, c"ArchStackSlot".as_ptr()),
        kArchStackPointerGreaterThan => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArchStackPointerGreaterThan".as_ptr());
        }
        kArchStackCheckOffset => return op_shl_char_traits_i8_i8_ptr(os, c"ArchStackCheckOffset".as_ptr()),
        kIeee754Float64Acos => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Acos".as_ptr()),
        kIeee754Float64Acosh => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Acosh".as_ptr()),
        kIeee754Float64Asin => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Asin".as_ptr()),
        kIeee754Float64Asinh => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Asinh".as_ptr()),
        kIeee754Float64Atan => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Atan".as_ptr()),
        kIeee754Float64Atanh => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Atanh".as_ptr()),
        kIeee754Float64Atan2 => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Atan2".as_ptr()),
        kIeee754Float64Cbrt => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Cbrt".as_ptr()),
        kIeee754Float64Cos => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Cos".as_ptr()),
        kIeee754Float64Cosh => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Cosh".as_ptr()),
        kIeee754Float64Exp => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Exp".as_ptr()),
        kIeee754Float64Expm1 => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Expm1".as_ptr()),
        kIeee754Float64Log => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Log".as_ptr()),
        kIeee754Float64Log1p => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Log1p".as_ptr()),
        kIeee754Float64Log10 => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Log10".as_ptr()),
        kIeee754Float64Log2 => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Log2".as_ptr()),
        kIeee754Float64Pow => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Pow".as_ptr()),
        kIeee754Float64Sin => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Sin".as_ptr()),
        kIeee754Float64Sinh => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Sinh".as_ptr()),
        kIeee754Float64Tan => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Tan".as_ptr()),
        kIeee754Float64Tanh => return op_shl_char_traits_i8_i8_ptr(os, c"Ieee754Float64Tanh".as_ptr()),
        kAtomicExchangeInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicExchangeInt8".as_ptr()),
        kAtomicExchangeUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicExchangeUint8".as_ptr()),
        kAtomicExchangeInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicExchangeInt16".as_ptr()),
        kAtomicExchangeUint16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicExchangeUint16".as_ptr()),
        kAtomicExchangeWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicExchangeWord32".as_ptr()),
        kAtomicExchangeWithWriteBarrier => {
            return op_shl_char_traits_i8_i8_ptr(os, c"AtomicExchangeWithWriteBarrier".as_ptr());
        }
        kAtomicCompareExchangeInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicCompareExchangeInt8".as_ptr()),
        kAtomicCompareExchangeUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicCompareExchangeUint8".as_ptr()),
        kAtomicCompareExchangeInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicCompareExchangeInt16".as_ptr()),
        kAtomicCompareExchangeUint16 => {
            return op_shl_char_traits_i8_i8_ptr(os, c"AtomicCompareExchangeUint16".as_ptr());
        }
        kAtomicCompareExchangeWord32 => {
            return op_shl_char_traits_i8_i8_ptr(os, c"AtomicCompareExchangeWord32".as_ptr());
        }
        kAtomicCompareExchangeWithWriteBarrier => {
            return op_shl_char_traits_i8_i8_ptr(os, c"AtomicCompareExchangeWithWriteBarrier".as_ptr());
        }
        kAtomicAddInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAddInt8".as_ptr()),
        kAtomicAddUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAddUint8".as_ptr()),
        kAtomicAddInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAddInt16".as_ptr()),
        kAtomicAddUint16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAddUint16".as_ptr()),
        kAtomicAddWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAddWord32".as_ptr()),
        kAtomicSubInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicSubInt8".as_ptr()),
        kAtomicSubUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicSubUint8".as_ptr()),
        kAtomicSubInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicSubInt16".as_ptr()),
        kAtomicSubUint16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicSubUint16".as_ptr()),
        kAtomicSubWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicSubWord32".as_ptr()),
        kAtomicAndInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAndInt8".as_ptr()),
        kAtomicAndUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAndUint8".as_ptr()),
        kAtomicAndInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAndInt16".as_ptr()),
        kAtomicAndUint16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAndUint16".as_ptr()),
        kAtomicAndWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicAndWord32".as_ptr()),
        kAtomicOrInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicOrInt8".as_ptr()),
        kAtomicOrUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicOrUint8".as_ptr()),
        kAtomicOrInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicOrInt16".as_ptr()),
        kAtomicOrUint16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicOrUint16".as_ptr()),
        kAtomicOrWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicOrWord32".as_ptr()),
        kAtomicXorInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicXorInt8".as_ptr()),
        kAtomicXorUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicXorUint8".as_ptr()),
        kAtomicXorInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicXorInt16".as_ptr()),
        kAtomicXorUint16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicXorUint16".as_ptr()),
        kAtomicXorWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicXorWord32".as_ptr()),
        kArchStoreWithWriteBarrier => return op_shl_char_traits_i8_i8_ptr(os, c"ArchStoreWithWriteBarrier".as_ptr()),
        kArchAtomicStoreWithWriteBarrier => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArchAtomicStoreWithWriteBarrier".as_ptr());
        }
        kArchStoreTrustedWithWriteBarrier => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArchStoreTrustedWithWriteBarrier".as_ptr());
        }
        kArchStoreSkippedWriteBarrier => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArchStoreSkippedWriteBarrier".as_ptr());
        }
        kArchAtomicStoreSkippedWriteBarrier => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArchAtomicStoreSkippedWriteBarrier".as_ptr());
        }
        kArchStoreTrustedSkippedWriteBarrier => {
            return op_shl_char_traits_i8_i8_ptr(os, c"ArchStoreTrustedSkippedWriteBarrier".as_ptr());
        }
        kAtomicLoadInt8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicLoadInt8".as_ptr()),
        kAtomicLoadUint8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicLoadUint8".as_ptr()),
        kAtomicLoadInt16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicLoadInt16".as_ptr()),
        kAtomicLoadUint16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicLoadUint16".as_ptr()),
        kAtomicLoadWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicLoadWord32".as_ptr()),
        kAtomicStoreWord8 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicStoreWord8".as_ptr()),
        kAtomicStoreWord16 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicStoreWord16".as_ptr()),
        kAtomicStoreWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"AtomicStoreWord32".as_ptr()),
        kArchLoadTrustedPointer => return op_shl_char_traits_i8_i8_ptr(os, c"ArchLoadTrustedPointer".as_ptr()),
        kX64F64x2PromoteLowF32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x2PromoteLowF32x4".as_ptr()),
        kX64Movb => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movb".as_ptr()),
        kX64Movdqu => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movdqu".as_ptr()),
        kX64Movl => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movl".as_ptr()),
        kX64Movq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movq".as_ptr()),
        kX64Movsd => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movsd".as_ptr()),
        kX64Movss => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movss".as_ptr()),
        kX64Movsh => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movsh".as_ptr()),
        kX64Movsxbl => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movsxbl".as_ptr()),
        kX64Movsxbq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movsxbq".as_ptr()),
        kX64Movsxlq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movsxlq".as_ptr()),
        kX64Movsxwl => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movsxwl".as_ptr()),
        kX64Movsxwq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movsxwq".as_ptr()),
        kX64Movw => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movw".as_ptr()),
        kX64Movzxbl => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movzxbl".as_ptr()),
        kX64Movzxbq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movzxbq".as_ptr()),
        kX64Movzxwl => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movzxwl".as_ptr()),
        kX64Movzxwq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movzxwq".as_ptr()),
        kX64Pextrb => return op_shl_char_traits_i8_i8_ptr(os, c"X64Pextrb".as_ptr()),
        kX64Pextrw => return op_shl_char_traits_i8_i8_ptr(os, c"X64Pextrw".as_ptr()),
        kX64Pinsrb => return op_shl_char_traits_i8_i8_ptr(os, c"X64Pinsrb".as_ptr()),
        kX64Pinsrd => return op_shl_char_traits_i8_i8_ptr(os, c"X64Pinsrd".as_ptr()),
        kX64Pinsrq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Pinsrq".as_ptr()),
        kX64Pinsrw => return op_shl_char_traits_i8_i8_ptr(os, c"X64Pinsrw".as_ptr()),
        kX64S128Load16Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load16Splat".as_ptr()),
        kX64S128Load16x4S => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load16x4S".as_ptr()),
        kX64S128Load16x4U => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load16x4U".as_ptr()),
        kX64S128Load32Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load32Splat".as_ptr()),
        kX64S128Load32x2S => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load32x2S".as_ptr()),
        kX64S128Load32x2U => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load32x2U".as_ptr()),
        kX64S128Load64Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load64Splat".as_ptr()),
        kX64S128Load8Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load8Splat".as_ptr()),
        kX64S128Load8x8S => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load8x8S".as_ptr()),
        kX64S128Load8x8U => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Load8x8U".as_ptr()),
        kX64S128Store32Lane => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Store32Lane".as_ptr()),
        kX64S128Store64Lane => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Store64Lane".as_ptr()),
        kX64Word64AtomicStoreWord64 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicStoreWord64".as_ptr()),
        kX64Word64AtomicAddUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicAddUint64".as_ptr()),
        kX64Word64AtomicSubUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicSubUint64".as_ptr()),
        kX64Word64AtomicAndUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicAndUint64".as_ptr()),
        kX64Word64AtomicOrUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicOrUint64".as_ptr()),
        kX64Word64AtomicXorUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicXorUint64".as_ptr()),
        kX64Word64AtomicExchangeUint64 => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicExchangeUint64".as_ptr());
        }
        kX64Word64AtomicCompareExchangeUint64 => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64Word64AtomicCompareExchangeUint64".as_ptr());
        }
        kX64Movdqu256 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Movdqu256".as_ptr()),
        kX64MovqDecompressTaggedSigned => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64MovqDecompressTaggedSigned".as_ptr());
        }
        kX64MovqDecompressTagged => return op_shl_char_traits_i8_i8_ptr(os, c"X64MovqDecompressTagged".as_ptr()),
        kX64MovqCompressTagged => return op_shl_char_traits_i8_i8_ptr(os, c"X64MovqCompressTagged".as_ptr()),
        kX64MovqDecompressProtected => return op_shl_char_traits_i8_i8_ptr(os, c"X64MovqDecompressProtected".as_ptr()),
        kX64S256Load8Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load8Splat".as_ptr()),
        kX64S256Load16Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load16Splat".as_ptr()),
        kX64S256Load32Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load32Splat".as_ptr()),
        kX64S256Load64Splat => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load64Splat".as_ptr()),
        kX64S256Load8x16S => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load8x16S".as_ptr()),
        kX64S256Load8x16U => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load8x16U".as_ptr()),
        kX64S256Load8x8U => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load8x8U".as_ptr()),
        kX64S256Load16x8S => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load16x8S".as_ptr()),
        kX64S256Load16x8U => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load16x8U".as_ptr()),
        kX64S256Load32x4S => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load32x4S".as_ptr()),
        kX64S256Load32x4U => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Load32x4U".as_ptr()),
        kSSEFloat32Add => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Add".as_ptr()),
        kSSEFloat32Sub => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Sub".as_ptr()),
        kSSEFloat32Mul => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Mul".as_ptr()),
        kSSEFloat32Div => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Div".as_ptr()),
        kSSEFloat64Add => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Add".as_ptr()),
        kSSEFloat64Sub => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Sub".as_ptr()),
        kSSEFloat64Mul => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Mul".as_ptr()),
        kSSEFloat64Div => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Div".as_ptr()),
        kAVXFloat32Add => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat32Add".as_ptr()),
        kAVXFloat32Sub => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat32Sub".as_ptr()),
        kAVXFloat32Mul => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat32Mul".as_ptr()),
        kAVXFloat32Div => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat32Div".as_ptr()),
        kAVXFloat64Add => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat64Add".as_ptr()),
        kAVXFloat64Sub => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat64Sub".as_ptr()),
        kAVXFloat64Mul => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat64Mul".as_ptr()),
        kAVXFloat64Div => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat64Div".as_ptr()),
        kX64Add => return op_shl_char_traits_i8_i8_ptr(os, c"X64Add".as_ptr()),
        kX64Add64_3 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Add64_3".as_ptr()),
        kX64Add128 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Add128".as_ptr()),
        kX64Add32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Add32".as_ptr()),
        kX64Sub128 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Sub128".as_ptr()),
        kX64And => return op_shl_char_traits_i8_i8_ptr(os, c"X64And".as_ptr()),
        kX64And32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64And32".as_ptr()),
        kX64Cmp => return op_shl_char_traits_i8_i8_ptr(os, c"X64Cmp".as_ptr()),
        kX64Cmp32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Cmp32".as_ptr()),
        kX64Cmp16 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Cmp16".as_ptr()),
        kX64Cmp8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Cmp8".as_ptr()),
        kX64Test => return op_shl_char_traits_i8_i8_ptr(os, c"X64Test".as_ptr()),
        kX64Test32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Test32".as_ptr()),
        kX64Test16 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Test16".as_ptr()),
        kX64Test8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Test8".as_ptr()),
        kX64Or => return op_shl_char_traits_i8_i8_ptr(os, c"X64Or".as_ptr()),
        kX64Or32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Or32".as_ptr()),
        kX64Xor => return op_shl_char_traits_i8_i8_ptr(os, c"X64Xor".as_ptr()),
        kX64Xor32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Xor32".as_ptr()),
        kX64Sub => return op_shl_char_traits_i8_i8_ptr(os, c"X64Sub".as_ptr()),
        kX64Sub32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Sub32".as_ptr()),
        kX64Imul => return op_shl_char_traits_i8_i8_ptr(os, c"X64Imul".as_ptr()),
        kX64ImulWide => return op_shl_char_traits_i8_i8_ptr(os, c"X64ImulWide".as_ptr()),
        kX64UmulWide => return op_shl_char_traits_i8_i8_ptr(os, c"X64UmulWide".as_ptr()),
        kX64Imul32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Imul32".as_ptr()),
        kX64ImulHigh32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64ImulHigh32".as_ptr()),
        kX64UmulHigh32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64UmulHigh32".as_ptr()),
        kX64Idiv => return op_shl_char_traits_i8_i8_ptr(os, c"X64Idiv".as_ptr()),
        kX64Idiv32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Idiv32".as_ptr()),
        kX64Udiv => return op_shl_char_traits_i8_i8_ptr(os, c"X64Udiv".as_ptr()),
        kX64Udiv32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Udiv32".as_ptr()),
        kX64Not => return op_shl_char_traits_i8_i8_ptr(os, c"X64Not".as_ptr()),
        kX64Not32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Not32".as_ptr()),
        kX64Neg => return op_shl_char_traits_i8_i8_ptr(os, c"X64Neg".as_ptr()),
        kX64Neg32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Neg32".as_ptr()),
        kX64Shl => return op_shl_char_traits_i8_i8_ptr(os, c"X64Shl".as_ptr()),
        kX64Shl32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Shl32".as_ptr()),
        kX64Shr => return op_shl_char_traits_i8_i8_ptr(os, c"X64Shr".as_ptr()),
        kX64Shr32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Shr32".as_ptr()),
        kX64Sar => return op_shl_char_traits_i8_i8_ptr(os, c"X64Sar".as_ptr()),
        kX64Sar32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Sar32".as_ptr()),
        kX64Rol => return op_shl_char_traits_i8_i8_ptr(os, c"X64Rol".as_ptr()),
        kX64Rol32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Rol32".as_ptr()),
        kX64Ror => return op_shl_char_traits_i8_i8_ptr(os, c"X64Ror".as_ptr()),
        kX64Ror32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Ror32".as_ptr()),
        kX64Lzcnt => return op_shl_char_traits_i8_i8_ptr(os, c"X64Lzcnt".as_ptr()),
        kX64Lzcnt32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Lzcnt32".as_ptr()),
        kX64Tzcnt => return op_shl_char_traits_i8_i8_ptr(os, c"X64Tzcnt".as_ptr()),
        kX64Tzcnt32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Tzcnt32".as_ptr()),
        kX64Popcnt => return op_shl_char_traits_i8_i8_ptr(os, c"X64Popcnt".as_ptr()),
        kX64Popcnt32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Popcnt32".as_ptr()),
        kX64Bswap => return op_shl_char_traits_i8_i8_ptr(os, c"X64Bswap".as_ptr()),
        kX64Bswap32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Bswap32".as_ptr()),
        kX64MFence => return op_shl_char_traits_i8_i8_ptr(os, c"X64MFence".as_ptr()),
        kX64LFence => return op_shl_char_traits_i8_i8_ptr(os, c"X64LFence".as_ptr()),
        kSSEFloat32Cmp => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Cmp".as_ptr()),
        kSSEFloat32Sqrt => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Sqrt".as_ptr()),
        kSSEFloat32ToFloat64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32ToFloat64".as_ptr()),
        kSSEFloat32ToInt32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32ToInt32".as_ptr()),
        kSSEFloat32ToUint32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32ToUint32".as_ptr()),
        kSSEFloat32Round => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Round".as_ptr()),
        kSSEFloat64Cmp => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Cmp".as_ptr()),
        kSSEFloat64Mod => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Mod".as_ptr()),
        kSSEFloat64Sqrt => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Sqrt".as_ptr()),
        kSSEFloat64Round => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Round".as_ptr()),
        kSSEFloat32Max => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Max".as_ptr()),
        kSSEFloat64Max => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Max".as_ptr()),
        kSSEFloat32Min => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32Min".as_ptr()),
        kSSEFloat64Min => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64Min".as_ptr()),
        kSSEFloat64ToFloat32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ToFloat32".as_ptr()),
        kSSEFloat64ToFloat16RawBits => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ToFloat16RawBits".as_ptr()),
        kSSEFloat16RawBitsToFloat64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat16RawBitsToFloat64".as_ptr()),
        kSSEFloat64ToInt32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ToInt32".as_ptr()),
        kSSEFloat64ToUint32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ToUint32".as_ptr()),
        kSSEFloat32ToInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32ToInt64".as_ptr()),
        kSSEFloat64ToInt64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ToInt64".as_ptr()),
        kSSEFloat32ToUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat32ToUint64".as_ptr()),
        kSSEFloat64ToUint64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ToUint64".as_ptr()),
        kSSEInt32ToFloat64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEInt32ToFloat64".as_ptr()),
        kSSEInt32ToFloat32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEInt32ToFloat32".as_ptr()),
        kSSEInt64ToFloat32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEInt64ToFloat32".as_ptr()),
        kSSEInt64ToFloat64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEInt64ToFloat64".as_ptr()),
        kSSEUint64ToFloat32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEUint64ToFloat32".as_ptr()),
        kSSEUint64ToFloat64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEUint64ToFloat64".as_ptr()),
        kSSEUint32ToFloat64 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEUint32ToFloat64".as_ptr()),
        kSSEUint32ToFloat32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEUint32ToFloat32".as_ptr()),
        kSSEFloat64ExtractLowWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ExtractLowWord32".as_ptr()),
        kSSEFloat64ExtractHighWord32 => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64ExtractHighWord32".as_ptr());
        }
        kSSEFloat64InsertLowWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64InsertLowWord32".as_ptr()),
        kSSEFloat64InsertHighWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64InsertHighWord32".as_ptr()),
        kSSEFloat64LoadLowWord32 => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64LoadLowWord32".as_ptr()),
        kSSEFloat64SilenceNaN => return op_shl_char_traits_i8_i8_ptr(os, c"SSEFloat64SilenceNaN".as_ptr()),
        kAVXFloat32Cmp => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat32Cmp".as_ptr()),
        kAVXFloat64Cmp => return op_shl_char_traits_i8_i8_ptr(os, c"AVXFloat64Cmp".as_ptr()),
        kX64Float64Abs => return op_shl_char_traits_i8_i8_ptr(os, c"X64Float64Abs".as_ptr()),
        kX64Float64Neg => return op_shl_char_traits_i8_i8_ptr(os, c"X64Float64Neg".as_ptr()),
        kX64Float32Abs => return op_shl_char_traits_i8_i8_ptr(os, c"X64Float32Abs".as_ptr()),
        kX64Float32Neg => return op_shl_char_traits_i8_i8_ptr(os, c"X64Float32Neg".as_ptr()),
        kX64MovqStoreTrustedPointer => return op_shl_char_traits_i8_i8_ptr(os, c"X64MovqStoreTrustedPointer".as_ptr()),
        kX64MovqEncodeSandboxedPointer => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64MovqEncodeSandboxedPointer".as_ptr());
        }
        kX64MovqDecodeSandboxedPointer => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64MovqDecodeSandboxedPointer".as_ptr());
        }
        kX64BitcastFI => return op_shl_char_traits_i8_i8_ptr(os, c"X64BitcastFI".as_ptr()),
        kX64BitcastDL => return op_shl_char_traits_i8_i8_ptr(os, c"X64BitcastDL".as_ptr()),
        kX64BitcastIF => return op_shl_char_traits_i8_i8_ptr(os, c"X64BitcastIF".as_ptr()),
        kX64BitcastLD => return op_shl_char_traits_i8_i8_ptr(os, c"X64BitcastLD".as_ptr()),
        kX64Lea32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Lea32".as_ptr()),
        kX64Lea => return op_shl_char_traits_i8_i8_ptr(os, c"X64Lea".as_ptr()),
        kX64Dec32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Dec32".as_ptr()),
        kX64Inc32 => return op_shl_char_traits_i8_i8_ptr(os, c"X64Inc32".as_ptr()),
        kX64Push => return op_shl_char_traits_i8_i8_ptr(os, c"X64Push".as_ptr()),
        kX64Poke => return op_shl_char_traits_i8_i8_ptr(os, c"X64Poke".as_ptr()),
        kX64Peek => return op_shl_char_traits_i8_i8_ptr(os, c"X64Peek".as_ptr()),
        kX64Cvttps2dq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Cvttps2dq".as_ptr()),
        kX64Cvttpd2dq => return op_shl_char_traits_i8_i8_ptr(os, c"X64Cvttpd2dq".as_ptr()),
        kX64I32x4TruncF64x2UZero => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4TruncF64x2UZero".as_ptr()),
        kX64I32x4TruncF32x4U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4TruncF32x4U".as_ptr()),
        kX64I32x8TruncF32x8U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8TruncF32x8U".as_ptr()),
        kX64FSplat => return op_shl_char_traits_i8_i8_ptr(os, c"X64FSplat".as_ptr()),
        kX64FExtractLane => return op_shl_char_traits_i8_i8_ptr(os, c"X64FExtractLane".as_ptr()),
        kX64FReplaceLane => return op_shl_char_traits_i8_i8_ptr(os, c"X64FReplaceLane".as_ptr()),
        kX64FAbs => return op_shl_char_traits_i8_i8_ptr(os, c"X64FAbs".as_ptr()),
        kX64FNeg => return op_shl_char_traits_i8_i8_ptr(os, c"X64FNeg".as_ptr()),
        kX64FSqrt => return op_shl_char_traits_i8_i8_ptr(os, c"X64FSqrt".as_ptr()),
        kX64FAdd => return op_shl_char_traits_i8_i8_ptr(os, c"X64FAdd".as_ptr()),
        kX64FSub => return op_shl_char_traits_i8_i8_ptr(os, c"X64FSub".as_ptr()),
        kX64FMul => return op_shl_char_traits_i8_i8_ptr(os, c"X64FMul".as_ptr()),
        kX64FDiv => return op_shl_char_traits_i8_i8_ptr(os, c"X64FDiv".as_ptr()),
        kX64FMin => return op_shl_char_traits_i8_i8_ptr(os, c"X64FMin".as_ptr()),
        kX64FMax => return op_shl_char_traits_i8_i8_ptr(os, c"X64FMax".as_ptr()),
        kX64FEq => return op_shl_char_traits_i8_i8_ptr(os, c"X64FEq".as_ptr()),
        kX64FNe => return op_shl_char_traits_i8_i8_ptr(os, c"X64FNe".as_ptr()),
        kX64FLt => return op_shl_char_traits_i8_i8_ptr(os, c"X64FLt".as_ptr()),
        kX64FLe => return op_shl_char_traits_i8_i8_ptr(os, c"X64FLe".as_ptr()),
        kX64F64x2Qfma => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x2Qfma".as_ptr()),
        kX64F64x2Qfms => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x2Qfms".as_ptr()),
        kX64Minpd => return op_shl_char_traits_i8_i8_ptr(os, c"X64Minpd".as_ptr()),
        kX64Maxpd => return op_shl_char_traits_i8_i8_ptr(os, c"X64Maxpd".as_ptr()),
        kX64F64x2Round => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x2Round".as_ptr()),
        kX64F64x2ConvertLowI32x4S => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x2ConvertLowI32x4S".as_ptr()),
        kX64F64x2ConvertLowI32x4U => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x2ConvertLowI32x4U".as_ptr()),
        kX64F32x4SConvertI32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x4SConvertI32x4".as_ptr()),
        kX64F32x8SConvertI32x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x8SConvertI32x8".as_ptr()),
        kX64F32x4UConvertI32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x4UConvertI32x4".as_ptr()),
        kX64F32x8UConvertI32x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x8UConvertI32x8".as_ptr()),
        kX64F32x4Qfma => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x4Qfma".as_ptr()),
        kX64F32x4Qfms => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x4Qfms".as_ptr()),
        kX64Minps => return op_shl_char_traits_i8_i8_ptr(os, c"X64Minps".as_ptr()),
        kX64Maxps => return op_shl_char_traits_i8_i8_ptr(os, c"X64Maxps".as_ptr()),
        kX64F32x4Round => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x4Round".as_ptr()),
        kX64F32x4DemoteF64x2Zero => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x4DemoteF64x2Zero".as_ptr()),
        kX64F16x8Round => return op_shl_char_traits_i8_i8_ptr(os, c"X64F16x8Round".as_ptr()),
        kX64I16x8SConvertF16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8SConvertF16x8".as_ptr()),
        kX64I16x8UConvertF16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8UConvertF16x8".as_ptr()),
        kX64F16x8SConvertI16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F16x8SConvertI16x8".as_ptr()),
        kX64F16x8UConvertI16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F16x8UConvertI16x8".as_ptr()),
        kX64F16x8DemoteF32x4Zero => return op_shl_char_traits_i8_i8_ptr(os, c"X64F16x8DemoteF32x4Zero".as_ptr()),
        kX64F16x8DemoteF64x2Zero => return op_shl_char_traits_i8_i8_ptr(os, c"X64F16x8DemoteF64x2Zero".as_ptr()),
        kX64F32x4PromoteLowF16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x4PromoteLowF16x8".as_ptr()),
        kX64F16x8Qfma => return op_shl_char_traits_i8_i8_ptr(os, c"X64F16x8Qfma".as_ptr()),
        kX64F16x8Qfms => return op_shl_char_traits_i8_i8_ptr(os, c"X64F16x8Qfms".as_ptr()),
        kX64Minph => return op_shl_char_traits_i8_i8_ptr(os, c"X64Minph".as_ptr()),
        kX64Maxph => return op_shl_char_traits_i8_i8_ptr(os, c"X64Maxph".as_ptr()),
        kX64ISplat => return op_shl_char_traits_i8_i8_ptr(os, c"X64ISplat".as_ptr()),
        kX64IExtractLane => return op_shl_char_traits_i8_i8_ptr(os, c"X64IExtractLane".as_ptr()),
        kX64IAbs => return op_shl_char_traits_i8_i8_ptr(os, c"X64IAbs".as_ptr()),
        kX64INeg => return op_shl_char_traits_i8_i8_ptr(os, c"X64INeg".as_ptr()),
        kX64IBitMask => return op_shl_char_traits_i8_i8_ptr(os, c"X64IBitMask".as_ptr()),
        kX64IShl => return op_shl_char_traits_i8_i8_ptr(os, c"X64IShl".as_ptr()),
        kX64IShrS => return op_shl_char_traits_i8_i8_ptr(os, c"X64IShrS".as_ptr()),
        kX64IAdd => return op_shl_char_traits_i8_i8_ptr(os, c"X64IAdd".as_ptr()),
        kX64ISub => return op_shl_char_traits_i8_i8_ptr(os, c"X64ISub".as_ptr()),
        kX64IMul => return op_shl_char_traits_i8_i8_ptr(os, c"X64IMul".as_ptr()),
        kX64IEq => return op_shl_char_traits_i8_i8_ptr(os, c"X64IEq".as_ptr()),
        kX64IGtS => return op_shl_char_traits_i8_i8_ptr(os, c"X64IGtS".as_ptr()),
        kX64IGeS => return op_shl_char_traits_i8_i8_ptr(os, c"X64IGeS".as_ptr()),
        kX64INe => return op_shl_char_traits_i8_i8_ptr(os, c"X64INe".as_ptr()),
        kX64IShrU => return op_shl_char_traits_i8_i8_ptr(os, c"X64IShrU".as_ptr()),
        kX64I64x2ExtMulLowI32x4S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2ExtMulLowI32x4S".as_ptr()),
        kX64I64x2ExtMulHighI32x4S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2ExtMulHighI32x4S".as_ptr()),
        kX64I64x2ExtMulLowI32x4U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2ExtMulLowI32x4U".as_ptr()),
        kX64I64x2ExtMulHighI32x4U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2ExtMulHighI32x4U".as_ptr()),
        kX64I64x2SConvertI32x4Low => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2SConvertI32x4Low".as_ptr()),
        kX64I64x2SConvertI32x4High => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2SConvertI32x4High".as_ptr()),
        kX64I64x4SConvertI32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x4SConvertI32x4".as_ptr()),
        kX64I64x2UConvertI32x4Low => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2UConvertI32x4Low".as_ptr()),
        kX64I64x2UConvertI32x4High => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x2UConvertI32x4High".as_ptr()),
        kX64I64x4UConvertI32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x4UConvertI32x4".as_ptr()),
        kX64I32x4SConvertF32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4SConvertF32x4".as_ptr()),
        kX64I32x8SConvertF32x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8SConvertF32x8".as_ptr()),
        kX64I32x4SConvertI16x8Low => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4SConvertI16x8Low".as_ptr()),
        kX64I32x4SConvertI16x8High => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4SConvertI16x8High".as_ptr()),
        kX64I32x8SConvertI16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8SConvertI16x8".as_ptr()),
        kX64IMinS => return op_shl_char_traits_i8_i8_ptr(os, c"X64IMinS".as_ptr()),
        kX64IMaxS => return op_shl_char_traits_i8_i8_ptr(os, c"X64IMaxS".as_ptr()),
        kX64I32x4UConvertF32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4UConvertF32x4".as_ptr()),
        kX64I32x8UConvertF32x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8UConvertF32x8".as_ptr()),
        kX64I32x4UConvertI16x8Low => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4UConvertI16x8Low".as_ptr()),
        kX64I32x4UConvertI16x8High => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4UConvertI16x8High".as_ptr()),
        kX64I32x8UConvertI16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8UConvertI16x8".as_ptr()),
        kX64IMinU => return op_shl_char_traits_i8_i8_ptr(os, c"X64IMinU".as_ptr()),
        kX64IMaxU => return op_shl_char_traits_i8_i8_ptr(os, c"X64IMaxU".as_ptr()),
        kX64IGtU => return op_shl_char_traits_i8_i8_ptr(os, c"X64IGtU".as_ptr()),
        kX64IGeU => return op_shl_char_traits_i8_i8_ptr(os, c"X64IGeU".as_ptr()),
        kX64I32x4DotI16x8S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4DotI16x8S".as_ptr()),
        kX64I32x8DotI16x16S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8DotI16x16S".as_ptr()),
        kX64I32x4DotI8x16I7x16AddS => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4DotI8x16I7x16AddS".as_ptr()),
        kX64I32x4ExtMulLowI16x8S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4ExtMulLowI16x8S".as_ptr()),
        kX64I32x4ExtMulHighI16x8S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4ExtMulHighI16x8S".as_ptr()),
        kX64I32x4ExtMulLowI16x8U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4ExtMulLowI16x8U".as_ptr()),
        kX64I32x4ExtMulHighI16x8U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4ExtMulHighI16x8U".as_ptr()),
        kX64I32x4ExtAddPairwiseI16x8S => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4ExtAddPairwiseI16x8S".as_ptr());
        }
        kX64I32x8ExtAddPairwiseI16x16S => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8ExtAddPairwiseI16x16S".as_ptr());
        }
        kX64I32x4ExtAddPairwiseI16x8U => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4ExtAddPairwiseI16x8U".as_ptr());
        }
        kX64I32x8ExtAddPairwiseI16x16U => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8ExtAddPairwiseI16x16U".as_ptr());
        }
        kX64I32x4TruncSatF64x2SZero => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4TruncSatF64x2SZero".as_ptr()),
        kX64I32x4TruncSatF64x2UZero => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x4TruncSatF64x2UZero".as_ptr()),
        kX64I32X4ShiftZeroExtendI8x16 => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I32X4ShiftZeroExtendI8x16".as_ptr());
        }
        kX64IExtractLaneS => return op_shl_char_traits_i8_i8_ptr(os, c"X64IExtractLaneS".as_ptr()),
        kX64I16x8SConvertI8x16Low => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8SConvertI8x16Low".as_ptr()),
        kX64I16x8SConvertI8x16High => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8SConvertI8x16High".as_ptr()),
        kX64I16x16SConvertI8x16 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16SConvertI8x16".as_ptr()),
        kX64I16x8SConvertI32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8SConvertI32x4".as_ptr()),
        kX64I16x16SConvertI32x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16SConvertI32x8".as_ptr()),
        kX64IAddSatS => return op_shl_char_traits_i8_i8_ptr(os, c"X64IAddSatS".as_ptr()),
        kX64ISubSatS => return op_shl_char_traits_i8_i8_ptr(os, c"X64ISubSatS".as_ptr()),
        kX64I16x8UConvertI8x16Low => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8UConvertI8x16Low".as_ptr()),
        kX64I16x8UConvertI8x16High => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8UConvertI8x16High".as_ptr()),
        kX64I16x16UConvertI8x16 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16UConvertI8x16".as_ptr()),
        kX64I16x8UConvertI32x4 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8UConvertI32x4".as_ptr()),
        kX64I16x16UConvertI32x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16UConvertI32x8".as_ptr()),
        kX64IAddSatU => return op_shl_char_traits_i8_i8_ptr(os, c"X64IAddSatU".as_ptr()),
        kX64ISubSatU => return op_shl_char_traits_i8_i8_ptr(os, c"X64ISubSatU".as_ptr()),
        kX64IRoundingAverageU => return op_shl_char_traits_i8_i8_ptr(os, c"X64IRoundingAverageU".as_ptr()),
        kX64I16x8ExtMulLowI8x16S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8ExtMulLowI8x16S".as_ptr()),
        kX64I16x8ExtMulHighI8x16S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8ExtMulHighI8x16S".as_ptr()),
        kX64I16x8ExtMulLowI8x16U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8ExtMulLowI8x16U".as_ptr()),
        kX64I16x8ExtMulHighI8x16U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8ExtMulHighI8x16U".as_ptr()),
        kX64I16x8ExtAddPairwiseI8x16S => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8ExtAddPairwiseI8x16S".as_ptr());
        }
        kX64I16x16ExtAddPairwiseI8x32S => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16ExtAddPairwiseI8x32S".as_ptr());
        }
        kX64I16x8ExtAddPairwiseI8x16U => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8ExtAddPairwiseI8x16U".as_ptr());
        }
        kX64I16x16ExtAddPairwiseI8x32U => {
            return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16ExtAddPairwiseI8x32U".as_ptr());
        }
        kX64I16x8Q15MulRSatS => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8Q15MulRSatS".as_ptr()),
        kX64I16x8RelaxedQ15MulRS => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8RelaxedQ15MulRS".as_ptr()),
        kX64I16x8DotI8x16I7x16S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x8DotI8x16I7x16S".as_ptr()),
        kX64I8x16SConvertI16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I8x16SConvertI16x8".as_ptr()),
        kX64I8x32SConvertI16x16 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I8x32SConvertI16x16".as_ptr()),
        kX64I8x16UConvertI16x8 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I8x16UConvertI16x8".as_ptr()),
        kX64I8x32UConvertI16x16 => return op_shl_char_traits_i8_i8_ptr(os, c"X64I8x32UConvertI16x16".as_ptr()),
        kX64S128Const => return op_shl_char_traits_i8_i8_ptr(os, c"X64S128Const".as_ptr()),
        kX64S256Const => return op_shl_char_traits_i8_i8_ptr(os, c"X64S256Const".as_ptr()),
        kX64SZero => return op_shl_char_traits_i8_i8_ptr(os, c"X64SZero".as_ptr()),
        kX64SAllOnes => return op_shl_char_traits_i8_i8_ptr(os, c"X64SAllOnes".as_ptr()),
        kX64SNot => return op_shl_char_traits_i8_i8_ptr(os, c"X64SNot".as_ptr()),
        kX64SAnd => return op_shl_char_traits_i8_i8_ptr(os, c"X64SAnd".as_ptr()),
        kX64SOr => return op_shl_char_traits_i8_i8_ptr(os, c"X64SOr".as_ptr()),
        kX64SXor => return op_shl_char_traits_i8_i8_ptr(os, c"X64SXor".as_ptr()),
        kX64SSelect => return op_shl_char_traits_i8_i8_ptr(os, c"X64SSelect".as_ptr()),
        kX64SAndNot => return op_shl_char_traits_i8_i8_ptr(os, c"X64SAndNot".as_ptr()),
        kX64I8x16Swizzle => return op_shl_char_traits_i8_i8_ptr(os, c"X64I8x16Swizzle".as_ptr()),
        kX64I8x16Shuffle => return op_shl_char_traits_i8_i8_ptr(os, c"X64I8x16Shuffle".as_ptr()),
        kX64Vpshufd => return op_shl_char_traits_i8_i8_ptr(os, c"X64Vpshufd".as_ptr()),
        kX64I8x16Popcnt => return op_shl_char_traits_i8_i8_ptr(os, c"X64I8x16Popcnt".as_ptr()),
        kX64Shufps => return op_shl_char_traits_i8_i8_ptr(os, c"X64Shufps".as_ptr()),
        kX64S32x4Rotate => return op_shl_char_traits_i8_i8_ptr(os, c"X64S32x4Rotate".as_ptr()),
        kX64S32x4Swizzle => return op_shl_char_traits_i8_i8_ptr(os, c"X64S32x4Swizzle".as_ptr()),
        kX64S32x4Shuffle => return op_shl_char_traits_i8_i8_ptr(os, c"X64S32x4Shuffle".as_ptr()),
        kX64S16x8Blend => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8Blend".as_ptr()),
        kX64S16x8HalfShuffle1 => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8HalfShuffle1".as_ptr()),
        kX64S16x8HalfShuffle2 => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8HalfShuffle2".as_ptr()),
        kX64S8x16Alignr => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16Alignr".as_ptr()),
        kX64S16x8Dup => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8Dup".as_ptr()),
        kX64S8x16Dup => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16Dup".as_ptr()),
        kX64S16x8UnzipHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8UnzipHigh".as_ptr()),
        kX64S16x8UnzipLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8UnzipLow".as_ptr()),
        kX64S8x16UnzipHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16UnzipHigh".as_ptr()),
        kX64S8x16UnzipLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16UnzipLow".as_ptr()),
        kX64S64x2UnpackHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S64x2UnpackHigh".as_ptr()),
        kX64S32x4UnpackHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S32x4UnpackHigh".as_ptr()),
        kX64S16x8UnpackHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8UnpackHigh".as_ptr()),
        kX64S8x16UnpackHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16UnpackHigh".as_ptr()),
        kX64S32x8UnpackHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S32x8UnpackHigh".as_ptr()),
        kX64S64x2UnpackLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S64x2UnpackLow".as_ptr()),
        kX64S32x4UnpackLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S32x4UnpackLow".as_ptr()),
        kX64S16x8UnpackLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S16x8UnpackLow".as_ptr()),
        kX64S8x16UnpackLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16UnpackLow".as_ptr()),
        kX64S32x8UnpackLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S32x8UnpackLow".as_ptr()),
        kX64S8x16TransposeLow => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16TransposeLow".as_ptr()),
        kX64S8x16TransposeHigh => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x16TransposeHigh".as_ptr()),
        kX64S8x8Reverse => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x8Reverse".as_ptr()),
        kX64S8x4Reverse => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x4Reverse".as_ptr()),
        kX64S8x2Reverse => return op_shl_char_traits_i8_i8_ptr(os, c"X64S8x2Reverse".as_ptr()),
        kX64V128AnyTrue => return op_shl_char_traits_i8_i8_ptr(os, c"X64V128AnyTrue".as_ptr()),
        kX64IAllTrue => return op_shl_char_traits_i8_i8_ptr(os, c"X64IAllTrue".as_ptr()),
        kX64Blendvpd => return op_shl_char_traits_i8_i8_ptr(os, c"X64Blendvpd".as_ptr()),
        kX64Blendvps => return op_shl_char_traits_i8_i8_ptr(os, c"X64Blendvps".as_ptr()),
        kX64Pblendvb => return op_shl_char_traits_i8_i8_ptr(os, c"X64Pblendvb".as_ptr()),
        kX64I64x4ExtMulI32x4S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x4ExtMulI32x4S".as_ptr()),
        kX64I64x4ExtMulI32x4U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I64x4ExtMulI32x4U".as_ptr()),
        kX64I32x8ExtMulI16x8S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8ExtMulI16x8S".as_ptr()),
        kX64I32x8ExtMulI16x8U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8ExtMulI16x8U".as_ptr()),
        kX64I16x16ExtMulI8x16S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16ExtMulI8x16S".as_ptr()),
        kX64I16x16ExtMulI8x16U => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16ExtMulI8x16U".as_ptr()),
        kX64TraceInstruction => return op_shl_char_traits_i8_i8_ptr(os, c"X64TraceInstruction".as_ptr()),
        kX64F32x8Pmin => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x8Pmin".as_ptr()),
        kX64F32x8Pmax => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x8Pmax".as_ptr()),
        kX64F64x4Pmin => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x4Pmin".as_ptr()),
        kX64F64x4Pmax => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x4Pmax".as_ptr()),
        kX64ExtractF128 => return op_shl_char_traits_i8_i8_ptr(os, c"X64ExtractF128".as_ptr()),
        kX64F32x8Qfma => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x8Qfma".as_ptr()),
        kX64F32x8Qfms => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x8Qfms".as_ptr()),
        kX64F64x4Qfma => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x4Qfma".as_ptr()),
        kX64F64x4Qfms => return op_shl_char_traits_i8_i8_ptr(os, c"X64F64x4Qfms".as_ptr()),
        kX64InsertI128 => return op_shl_char_traits_i8_i8_ptr(os, c"X64InsertI128".as_ptr()),
        kX64I32x8DotI8x32I7x32AddS => return op_shl_char_traits_i8_i8_ptr(os, c"X64I32x8DotI8x32I7x32AddS".as_ptr()),
        kX64I16x16DotI8x32I7x32S => return op_shl_char_traits_i8_i8_ptr(os, c"X64I16x16DotI8x32I7x32S".as_ptr()),
        kX64F32x8Round => return op_shl_char_traits_i8_i8_ptr(os, c"X64F32x8Round".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_AddressingMode_ref(os: *mut ostream, am: *const AddressingMode) -> *mut ostream {
    match *am {
        kMode_None => return os,
        kMode_MR => return op_shl_char_traits_i8_i8_ptr(os, c"MR".as_ptr()),
        kMode_MRI => return op_shl_char_traits_i8_i8_ptr(os, c"MRI".as_ptr()),
        kMode_MR1 => return op_shl_char_traits_i8_i8_ptr(os, c"MR1".as_ptr()),
        kMode_MR2 => return op_shl_char_traits_i8_i8_ptr(os, c"MR2".as_ptr()),
        kMode_MR4 => return op_shl_char_traits_i8_i8_ptr(os, c"MR4".as_ptr()),
        kMode_MR8 => return op_shl_char_traits_i8_i8_ptr(os, c"MR8".as_ptr()),
        kMode_MR1I => return op_shl_char_traits_i8_i8_ptr(os, c"MR1I".as_ptr()),
        kMode_MR2I => return op_shl_char_traits_i8_i8_ptr(os, c"MR2I".as_ptr()),
        kMode_MR4I => return op_shl_char_traits_i8_i8_ptr(os, c"MR4I".as_ptr()),
        kMode_MR8I => return op_shl_char_traits_i8_i8_ptr(os, c"MR8I".as_ptr()),
        kMode_M1 => return op_shl_char_traits_i8_i8_ptr(os, c"M1".as_ptr()),
        kMode_M2 => return op_shl_char_traits_i8_i8_ptr(os, c"M2".as_ptr()),
        kMode_M4 => return op_shl_char_traits_i8_i8_ptr(os, c"M4".as_ptr()),
        kMode_M8 => return op_shl_char_traits_i8_i8_ptr(os, c"M8".as_ptr()),
        kMode_M1I => return op_shl_char_traits_i8_i8_ptr(os, c"M1I".as_ptr()),
        kMode_M2I => return op_shl_char_traits_i8_i8_ptr(os, c"M2I".as_ptr()),
        kMode_M4I => return op_shl_char_traits_i8_i8_ptr(os, c"M4I".as_ptr()),
        kMode_M8I => return op_shl_char_traits_i8_i8_ptr(os, c"M8I".as_ptr()),
        kMode_Root => return op_shl_char_traits_i8_i8_ptr(os, c"Root".as_ptr()),
        kMode_MCR => return op_shl_char_traits_i8_i8_ptr(os, c"MCR".as_ptr()),
        kMode_MCRI => return op_shl_char_traits_i8_i8_ptr(os, c"MCRI".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_FlagsMode_ref(os: *mut ostream, fm: *const FlagsMode) -> *mut ostream {
    match *fm {
        kFlags_none => return os,
        kFlags_branch => return op_shl_char_traits_i8_i8_ptr(os, c"branch".as_ptr()),
        kFlags_deoptimize => return op_shl_char_traits_i8_i8_ptr(os, c"deoptimize".as_ptr()),
        kFlags_set => return op_shl_char_traits_i8_i8_ptr(os, c"set".as_ptr()),
        kFlags_trap => return op_shl_char_traits_i8_i8_ptr(os, c"trap".as_ptr()),
        kFlags_select => return op_shl_char_traits_i8_i8_ptr(os, c"select".as_ptr()),
        kFlags_conditional_trap => return op_shl_char_traits_i8_i8_ptr(os, c"conditional trap".as_ptr()),
        kFlags_conditional_branch => return op_shl_char_traits_i8_i8_ptr(os, c"conditional branch".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_FlagsCondition_ref(os: *mut ostream, fc: *const FlagsCondition) -> *mut ostream {
    match *fc {
        kEqual => return op_shl_char_traits_i8_i8_ptr(os, c"equal".as_ptr()),
        kNotEqual => return op_shl_char_traits_i8_i8_ptr(os, c"not equal".as_ptr()),
        kSignedLessThan => return op_shl_char_traits_i8_i8_ptr(os, c"signed less than".as_ptr()),
        kSignedGreaterThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"signed greater than or equal".as_ptr()),
        kSignedLessThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"signed less than or equal".as_ptr()),
        kSignedGreaterThan => return op_shl_char_traits_i8_i8_ptr(os, c"signed greater than".as_ptr()),
        kUnsignedLessThan => return op_shl_char_traits_i8_i8_ptr(os, c"unsigned less than".as_ptr()),
        kUnsignedGreaterThanOrEqual => {
            return op_shl_char_traits_i8_i8_ptr(os, c"unsigned greater than or equal".as_ptr());
        }
        kUnsignedLessThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"unsigned less than or equal".as_ptr()),
        kUnsignedGreaterThan => return op_shl_char_traits_i8_i8_ptr(os, c"unsigned greater than".as_ptr()),
        kFloatLessThanOrUnordered => return op_shl_char_traits_i8_i8_ptr(os, c"less than or unordered (FP)".as_ptr()),
        kFloatGreaterThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"greater than or equal (FP)".as_ptr()),
        kFloatLessThanOrEqual => return op_shl_char_traits_i8_i8_ptr(os, c"less than or equal (FP)".as_ptr()),
        kFloatGreaterThanOrUnordered => {
            return op_shl_char_traits_i8_i8_ptr(os, c"greater than or unordered (FP)".as_ptr());
        }
        kFloatLessThan => return op_shl_char_traits_i8_i8_ptr(os, c"less than (FP)".as_ptr()),
        kFloatGreaterThanOrEqualOrUnordered => {
            return op_shl_char_traits_i8_i8_ptr(os, c"greater than, equal or unordered (FP)".as_ptr());
        }
        kFloatLessThanOrEqualOrUnordered => {
            return op_shl_char_traits_i8_i8_ptr(os, c"less than, equal or unordered (FP)".as_ptr());
        }
        kFloatGreaterThan => return op_shl_char_traits_i8_i8_ptr(os, c"greater than (FP)".as_ptr()),
        kUnorderedEqual => return op_shl_char_traits_i8_i8_ptr(os, c"unordered equal".as_ptr()),
        kUnorderedNotEqual => return op_shl_char_traits_i8_i8_ptr(os, c"unordered not equal".as_ptr()),
        kOverflow => return op_shl_char_traits_i8_i8_ptr(os, c"overflow".as_ptr()),
        kNotOverflow => return op_shl_char_traits_i8_i8_ptr(os, c"not overflow".as_ptr()),
        kPositiveOrZero => return op_shl_char_traits_i8_i8_ptr(os, c"positive or zero".as_ptr()),
        kNegative => return op_shl_char_traits_i8_i8_ptr(os, c"negative".as_ptr()),
        kIsNaN => return op_shl_char_traits_i8_i8_ptr(os, c"is nan".as_ptr()),
        kIsNotNaN => return op_shl_char_traits_i8_i8_ptr(os, c"is not nan".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_shl_Instruction_ref(os: *mut ostream, instr: *const Instruction) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, c"gap ".as_ptr());
    let mut i = Instruction::FIRST_GAP_POSITION as i32;
    while i <= Instruction::LAST_GAP_POSITION as i32 {
        op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr());
        if !(*Instruction::parallel_moves_const(instr).offset(i as isize)).is_null() {
            op_shl_ParallelMove_ref(os, *Instruction::parallel_moves_const(instr).offset(i as isize));
        }
        op_shl_char_traits_i8_i8_ptr(os, c") ".as_ptr());
        i = i.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c"\n          ".as_ptr());
    if Instruction::OutputCount(instr) == 1 {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_InstructionOperand_ref(os, Instruction::OutputAt_const(instr, 0)),
            c" = ".as_ptr(),
        );
    } else if Instruction::OutputCount(instr) > 1 {
        op_shl_InstructionOperand_ref(
            op_shl_char_traits_i8_i8_ptr(os, c"(".as_ptr()),
            Instruction::OutputAt_const(instr, 0),
        );
        let mut i: usize = 1;
        while i < Instruction::OutputCount(instr) {
            op_shl_InstructionOperand_ref(
                op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
                Instruction::OutputAt_const(instr, i),
            );
            i = i.wrapping_add(1);
        }
        op_shl_char_traits_i8_i8_ptr(os, c") = ".as_ptr());
    }
    op_shl_ArchOpcode_ref(
        os,
        &ArchOpcodeField::base_decode_u32_f0a0f::<{ ArchOpcodeField::base_kMask_abd1f }, { base_kShift_185f4 }>(
            Instruction::opcode(instr),
        ),
    );
    let am = AddressingModeField::base_decode_u32_b9b77::<
        { AddressingModeField::base_kMask_b8a30 },
        { base_kShift_f0bc7 },
    >(Instruction::opcode(instr));
    if am != kMode_None {
        op_shl_AddressingMode_ref(
            op_shl_char_traits_i8_i8_ptr(os, c" : ".as_ptr()),
            &AddressingModeField::base_decode_u32_b9b77::<
                { AddressingModeField::base_kMask_b8a30 },
                { base_kShift_f0bc7 },
            >(Instruction::opcode(instr)),
        );
    }
    let fm = FlagsModeField::base_decode_u32_f0a0f::<{ FlagsModeField::base_kMask_4535f }, { base_kShift_c9e3a }>(
        Instruction::opcode(instr),
    );
    if fm != kFlags_none {
        op_shl_FlagsCondition_ref(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_FlagsMode_ref(op_shl_char_traits_i8_i8_ptr(os, c" && ".as_ptr()), &raw const fm),
                c" if ".as_ptr(),
            ),
            &FlagsConditionField::base_decode_u32_b9b77::<
                { FlagsConditionField::base_kMask_365af },
                { base_kShift_28f21 },
            >(Instruction::opcode(instr)),
        );
    }
    let mut i: usize = 0;
    while i < Instruction::InputCount(instr) {
        op_shl_InstructionOperand_ref(
            op_shl_char_traits_i8_i8_ptr(os, c" ".as_ptr()),
            Instruction::InputAt_const(instr, i),
        );
        i = i.wrapping_add(1);
    }
    os
}

impl Constant {
    pub unsafe fn ctor(this: *mut Self, v: i32) {
        (*this).type_ = Self::kInt32;
        (*this).rmode_ = RelocInfo::NO_INFO;
        (*this).value_ = v as isize;
    }

    pub unsafe fn ctor_RelocatablePtrConstantInfo(this: *mut Self, info: RelocatablePtrConstantInfo) {
        (*this).rmode_ = RelocInfo::NO_INFO;
        if info.type_() == RelocatablePtrConstantInfo::kInt32 {
            (*this).type_ = Self::kInt32;
        } else if info.type_() == RelocatablePtrConstantInfo::kInt64 {
            (*this).type_ = Self::kInt64;
        } else {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        (*this).value_ = info.value();
        (*this).rmode_ = info.rmode();
    }

    pub unsafe fn ToHeapObject(this: *const Self) -> Handle<HeapObject> {
        let value = Handle::<HeapObject>::new_usize_ptr((*this).value_ as usize as *mut usize);
        value
    }

    pub unsafe fn ToCode(this: *const Self) -> Handle<Code> {
        let value = Handle::<Code>::new_usize_ptr((*this).value_ as usize as *mut usize);
        value
    }
}

pub unsafe fn op_shl(os: *mut ostream, constant: *const Constant) -> *mut ostream {
    match (*constant).type_() {
        Constant::kInt32 => return ostream::op_shl_i32(os, (*constant).ToInt32()),
        Constant::kInt64 => {
            return op_shl_char_traits_i8_i8_ptr(ostream::op_shl_isize(os, (*constant).ToInt64()), c"l".as_ptr());
        }
        Constant::kFloat32 => {
            return op_shl_char_traits_i8_i8_ptr(ostream::op_shl_f32(os, (*constant).ToFloat32()), c"f".as_ptr());
        }
        Constant::kFloat64 => return ostream::op_shl_f64(os, Constant::ToFloat64(constant).value()),
        Constant::kExternalReference => {
            return crate::src::codegen::external_reference::op_shl(os, (*constant).ToExternalReference());
        }
        // Fall through.
        Constant::kHeapObject | Constant::kCompressedHeapObject => {
            return crate::src::objects::objects::op_shl(
                os,
                &Brief::new::<1>(Constant::ToHeapObject(constant).internal_op_deref_const_34859().base),
            );
        }
        Constant::kRpoNumber => {
            return ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(os, c"RPO".as_ptr()),
                (*constant).ToRpoNumber().ToInt(),
            );
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl PhiInstruction {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, virtual_register: i32, input_count: usize) {
        (*this).virtual_register_ = virtual_register;
        (*this).output_ = UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::NONE, virtual_register).base;
        (*this).operands_ =
            ZoneVector::<i32>::new_usize_T_Zone_ptr(input_count, InstructionOperand::kInvalidVirtualRegister, zone);
    }

    pub unsafe fn SetInput(this: *mut Self, offset: usize, virtual_register: i32) {
        *ZoneVector::<i32>::op_index(&raw mut (*this).operands_, offset) = virtual_register;
    }

    pub unsafe fn RenameInput(this: *mut Self, offset: usize, virtual_register: i32) {
        *ZoneVector::<i32>::op_index(&raw mut (*this).operands_, offset) = virtual_register;
    }
}

impl InstructionBlock {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        rpo_number: RpoNumber,
        loop_header: RpoNumber,
        loop_end: RpoNumber,
        dominator: RpoNumber,
        deferred: bool,
        handler: bool,
    ) {
        (*this).successors_ = ZoneVector::<RpoNumber>::new(zone);
        (*this).predecessors_ = ZoneVector::<RpoNumber>::new(zone);
        (*this).phis_ = ZoneVector::<*mut PhiInstruction>::new(zone);
        (*this).ao_number_ = RpoNumber::Invalid();
        (*this).rpo_number_ = rpo_number;
        (*this).loop_header_ = loop_header;
        (*this).loop_end_ = loop_end;
        (*this).pgo_execution_count_ = 0;
        (*this).dominator_ = dominator;
        (*this).code_end_ = -1;
        (*this).bits_132 = 0;
        (*this).set_deferred_(deferred);
        (*this).set_handler_(handler);
        (*this).set_needs_frame_(!(*v8_flags.p()).turbo_elide_frames.to_bool());
        (*this).set_must_construct_frame_(false);
        (*this).bits_133 = 0;
    }

    pub unsafe fn PredecessorIndexOf(this: *const Self, rpo_number: RpoNumber) -> usize {
        let mut j: usize = 0;
        let mut i = ZoneVector::<RpoNumber>::begin_const(&raw const (*this).predecessors_);
        while i != ZoneVector::<RpoNumber>::end_const(&raw const (*this).predecessors_) {
            if (*i).op_eq(rpo_number) {
                break;
            }
            i = i.add(1);
            j = j.wrapping_add(1);
        }
        j
    }
}

pub unsafe fn GetRpo_BasicBlock_ptr(block: *const BasicBlock) -> RpoNumber {
    if block.is_null() {
        return RpoNumber::Invalid();
    }
    RpoNumber::FromInt(BasicBlock::rpo_number(block))
}

pub unsafe fn GetRpo(block: *const Block) -> RpoNumber {
    if block.is_null() {
        return RpoNumber::Invalid();
    }
    RpoNumber::FromInt(Block::index(block).id() as i32)
}

pub unsafe fn GetLoopEndRpo_BasicBlock_ptr(block: *const BasicBlock) -> RpoNumber {
    if !BasicBlock::IsLoopHeader(block) {
        return RpoNumber::Invalid();
    }
    RpoNumber::FromInt(BasicBlock::rpo_number(BasicBlock::loop_end(block)))
}

pub unsafe fn GetLoopEndRpo(block: *const Block) -> RpoNumber {
    if !Block::IsLoop(block) {
        return RpoNumber::Invalid();
    }
    // In Turbofan, the `block->loop_end()` refers to the first after (outside)
    // the loop. In the relevant use cases, we retrieve the backedge block by
    // subtracting one from the rpo_number, so for Turboshaft we "fake" this by
    // adding 1 to the backedge block's rpo_number.
    RpoNumber::FromInt(GetRpo(Block::LastPredecessor(block)).ToInt().wrapping_add(1))
}

pub unsafe fn InstructionBlockFor(zone: *mut Zone, block: *const BasicBlock) -> *mut InstructionBlock {
    let is_handler =
        !BasicBlock::empty(block) && Node::opcode(*BasicBlock::front_const(block)) == IrOpcode::kIfException;
    let instr_block = Zone::New_InstructionBlock(
        zone,
        zone,
        GetRpo_BasicBlock_ptr(block),
        GetRpo_BasicBlock_ptr(BasicBlock::loop_header(block)),
        GetLoopEndRpo_BasicBlock_ptr(block),
        GetRpo_BasicBlock_ptr(BasicBlock::dominator(block)),
        BasicBlock::deferred(block),
        is_handler,
    );
    // Map successors and predecessors
    ZoneVector::<RpoNumber>::internal_reserve_usize_5e1d3(
        InstructionBlock::successors(instr_block),
        BasicBlock::SuccessorCount(block),
    );
    let range_1 = BasicBlock::successors_const(block);
    for successor in rt::values(
        ZoneVector::<*mut BasicBlock>::begin_const(range_1),
        ZoneVector::<*mut BasicBlock>::end_const(range_1),
    ) {
        ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
            InstructionBlock::successors(instr_block),
            &mut GetRpo_BasicBlock_ptr(successor),
        );
    }
    ZoneVector::<RpoNumber>::internal_reserve_usize_5e1d3(
        InstructionBlock::predecessors(instr_block),
        BasicBlock::PredecessorCount(block),
    );
    let range_2 = BasicBlock::predecessors_const(block);
    for predecessor in rt::values(
        ZoneVector::<*mut BasicBlock>::begin_const(range_2),
        ZoneVector::<*mut BasicBlock>::end_const(range_2),
    ) {
        ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
            InstructionBlock::predecessors(instr_block),
            &mut GetRpo_BasicBlock_ptr(predecessor),
        );
    }
    instr_block
}

pub unsafe fn InstructionBlockFor_Graph_ref(
    zone: *mut Zone,
    graph: *const Graph,
    block: *const Block,
    loop_header: *const Block,
) -> *mut InstructionBlock {
    let is_handler = Operation::turboshaft_Is_const_1005_d8ecd::<
        { OperationT::<CatchBlockBeginOp>::turboshaft_opcode_32807 },
    >(Block::FirstOperation(block, graph));
    let deferred = Block::get_custom_data(block, block_custom_data_kind::kDeferredInSchedule) != 0;
    let instr_block = Zone::New_InstructionBlock(
        zone,
        zone,
        GetRpo(block),
        GetRpo(loop_header),
        GetLoopEndRpo(block),
        GetRpo(RandomAccessStackDominatorNode_Block::GetDominator(
            block as *const RandomAccessStackDominatorNode_Block,
        )),
        deferred,
        is_handler,
    );
    // Map successors and predecessors.
    rt::local!(succs, SmallVector_Block_ptr_4);
    SuccessorBlocks(succs, Block::turboshaft_LastOperation_Graph_ref_const_7c866(block, graph));
    let _succs = rt::guard(succs);
    ZoneVector::<RpoNumber>::internal_reserve_usize_5e1d3(
        InstructionBlock::successors(instr_block),
        SmallVector_Block_ptr_4::size(succs),
    );
    for at_1 in rt::each(SmallVector_Block_ptr_4::begin(succs), SmallVector_Block_ptr_4::end(succs)) {
        let successor = *at_1 as *const Block;
        ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
            InstructionBlock::successors(instr_block),
            &mut GetRpo(successor),
        );
    }
    ZoneVector::<RpoNumber>::internal_reserve_usize_5e1d3(
        InstructionBlock::predecessors(instr_block),
        Block::PredecessorCount(block) as usize,
    );
    let mut predecessor = Block::LastPredecessor(block) as *const Block;
    while !predecessor.is_null() {
        ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
            InstructionBlock::predecessors(instr_block),
            &mut GetRpo(predecessor),
        );
        predecessor = Block::NeighboringPredecessor(predecessor);
    }
    __Cr_reverse_T_T_54_e3b37::<RpoNumber>(
        ZoneVector::<RpoNumber>::begin(InstructionBlock::predecessors(instr_block)),
        ZoneVector::<RpoNumber>::end(InstructionBlock::predecessors(instr_block)),
    );
    InstructionBlock::set_pgo_execution_count(instr_block, Block::pgo_execution_count(block));
    instr_block
}

pub unsafe fn op_shl_PrintableInstructionBlock_ref(
    os: *mut ostream,
    printable_block: *const PrintableInstructionBlock,
) -> *mut ostream {
    let block = (*printable_block).block_;
    let code = (*printable_block).code_;
    op_shl_RpoNumber_ref(op_shl_char_traits_i8_i8_ptr(os, c"B".as_ptr()), &InstructionBlock::rpo_number(block));
    if InstructionBlock::ao_number(block).IsValid() {
        op_shl_RpoNumber_ref(op_shl_char_traits_i8_i8_ptr(os, c": AO#".as_ptr()), &InstructionBlock::ao_number(block));
    } else {
        op_shl_char_traits_i8_i8_ptr(os, c": AO#?".as_ptr());
    }
    if InstructionBlock::IsDeferred(block) {
        op_shl_char_traits_i8_i8_ptr(os, c" (deferred)".as_ptr());
    }
    if !InstructionBlock::needs_frame(block) {
        op_shl_char_traits_i8_i8_ptr(os, c" (no frame)".as_ptr());
    }
    if InstructionBlock::must_construct_frame(block) {
        op_shl_char_traits_i8_i8_ptr(os, c" (construct frame)".as_ptr());
    }
    if InstructionBlock::must_deconstruct_frame(block) {
        op_shl_char_traits_i8_i8_ptr(os, c" (deconstruct frame)".as_ptr());
    }
    if InstructionBlock::IsLoopHeader(block) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_RpoNumber_ref(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_RpoNumber_ref(
                        op_shl_char_traits_i8_i8_ptr(os, c" loop blocks: [".as_ptr()),
                        &InstructionBlock::rpo_number(block),
                    ),
                    c", ".as_ptr(),
                ),
                &InstructionBlock::loop_end(block),
            ),
            c")".as_ptr(),
        );
    }
    op_shl_char_traits_i8_i8_ptr(
        ostream::__Cr_op_shl_fn_54236(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_i32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_i32(
                            op_shl_char_traits_i8_i8_ptr(os, c"  instructions: [".as_ptr()),
                            InstructionBlock::code_start(block),
                        ),
                        c", ".as_ptr(),
                    ),
                    InstructionBlock::code_end(block),
                ),
                c")".as_ptr(),
            ),
            Some(endl_i8_char_traits_i8),
        ),
        c" predecessors:".as_ptr(),
    );
    let range_1 = InstructionBlock::predecessors_const(block);
    for pred in rt::values(ZoneVector::<RpoNumber>::begin_const(range_1), ZoneVector::<RpoNumber>::end_const(range_1)) {
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" B".as_ptr()), pred.ToInt());
    }
    ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
    let range_2 = InstructionBlock::phis(block);
    for at_2 in rt::each(
        ZoneVector::<*mut PhiInstruction>::begin_const(range_2),
        ZoneVector::<*mut PhiInstruction>::end_const(range_2),
    ) {
        let phi = *at_2 as *const PhiInstruction;
        op_shl_char_traits_i8_i8_ptr(
            op_shl_InstructionOperand_ref(
                op_shl_char_traits_i8_i8_ptr(os, c"     phi: ".as_ptr()),
                PhiInstruction::output_const(phi),
            ),
            c" =".as_ptr(),
        );
        let range_3 = PhiInstruction::operands(phi);
        for input in rt::values(ZoneVector::<i32>::begin_const(range_3), ZoneVector::<i32>::end_const(range_3)) {
            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" v".as_ptr()), input);
        }
        ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
    }
    let mut j = InstructionBlock::first_instruction_index(block);
    while j <= InstructionBlock::last_instruction_index(block) {
        ostream::__Cr_op_shl_fn_54236(
            op_shl_Instruction_ref(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_i8_char_traits_i8(op_shl_char_traits_i8_i8_ptr(os, c"   ".as_ptr()), setw(5)),
                        j,
                    ),
                    c": ".as_ptr(),
                ),
                InstructionSequence::InstructionAt(code, j),
            ),
            Some(endl_i8_char_traits_i8),
        );
        j = j.wrapping_add(1);
    }
    op_shl_char_traits_i8_i8_ptr(os, c" successors:".as_ptr());
    let range_4 = InstructionBlock::successors_const(block);
    for succ in rt::values(ZoneVector::<RpoNumber>::begin_const(range_4), ZoneVector::<RpoNumber>::end_const(range_4)) {
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c" B".as_ptr()), succ.ToInt());
    }
    ostream::__Cr_op_shl_fn_54236(os, Some(endl_i8_char_traits_i8));
    os
}

impl InstructionSequence {
    pub unsafe fn InstructionBlocksFor_Schedule_ptr(
        zone: *mut Zone,
        schedule: *const Schedule,
    ) -> *mut ZoneVector<*mut InstructionBlock> {
        let blocks = Zone::AllocateArray::<ZoneVector<*mut InstructionBlock>>(zone, 1);
        rt::new_at(
            blocks,
            ZoneVector::<*mut InstructionBlock>::new_usize_T_Zone_ptr(
                ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order_const(schedule)) as i32 as usize,
                std::ptr::null_mut::<InstructionBlock>(),
                zone,
            ),
        );
        let mut rpo_number: usize = 0;
        let mut it = ZoneVector::<*mut BasicBlock>::begin_const(Schedule::rpo_order_const(schedule));
        while it != ZoneVector::<*mut BasicBlock>::end_const(Schedule::rpo_order_const(schedule)) {
            *ZoneVector::<*mut InstructionBlock>::op_index(blocks, rpo_number) = InstructionBlockFor(zone, *it);
            it = it.add(1);
            rpo_number = rpo_number.wrapping_add(1);
        }
        blocks
    }

    pub unsafe fn InstructionBlocksFor(zone: *mut Zone, graph: *const Graph) -> *mut ZoneVector<*mut InstructionBlock> {
        let blocks = Zone::AllocateArray::<ZoneVector<*mut InstructionBlock>>(zone, 1);
        rt::new_at(
            blocks,
            ZoneVector::<*mut InstructionBlock>::new_usize_T_Zone_ptr(
                Graph::block_count(graph) as i32 as usize,
                std::ptr::null_mut::<InstructionBlock>(),
                zone,
            ),
        );
        let mut rpo_number: usize = 0;
        // TODO(dmercadier): currently, the LoopFinder is just used to compute loop
        // headers. Since it's somewhat expensive to compute this, we should also use
        // the LoopFinder to compute the special RPO (we would only need to run the
        // LoopFinder once to compute both the special RPO and the loop headers).
        rt::local!(loop_finder, LoopFinder);
        LoopFinder::ctor(loop_finder, zone, graph, EnumSet::<u8, i8>::base_new_cc213());
        let _loop_finder = rt::guard(loop_finder);
        let range_1 = Graph::blocks_const(graph);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while !begin_1.op_eq(end_1) {
            let block = begin_1.op_deref();
            *ZoneVector::<*mut InstructionBlock>::op_index(blocks, rpo_number) =
                InstructionBlockFor_Graph_ref(zone, graph, block, LoopFinder::GetLoopHeader(loop_finder, block));
            rpo_number = rpo_number.wrapping_add(1);
            DerefPtrIterator::<*const Block>::op_inc(&raw mut begin_1);
        }
        blocks
    }

    pub unsafe fn ValidateEdgeSplitForm(this: *const Self) {
        // Validate blocks are in edge-split form: no block with multiple successors
        // has an edge to a block (== a successor) with more than one predecessors.
        let range_1 = Self::instruction_blocks(this);
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if InstructionBlock::SuccessorCount(block) > 1 {
                let range_2 = InstructionBlock::successors_const(block);
                for successor_id in
                    rt::each(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
                {
                    let successor = Self::InstructionBlockAt_const(this, *successor_id);
                    // Expect precisely one predecessor: "block".
                    rt::check!(
                        InstructionBlock::PredecessorCount(successor) == 1
                            && (*ZoneVector::<RpoNumber>::op_index_const(
                                InstructionBlock::predecessors_const(successor),
                                0
                            ))
                            .op_eq(InstructionBlock::rpo_number(block)),
                        V8_Fatal,
                        c"successor->PredecessorCount() == 1 && successor->predecessors()[0] == block->rpo_number()"
                    );
                }
            }
        }
    }

    pub unsafe fn ValidateDeferredBlockExitPaths(this: *const Self) {
        // A deferred block with more than one successor must have all its successors
        // deferred.
        let range_1 = Self::instruction_blocks(this);
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if !InstructionBlock::IsDeferred(block) || InstructionBlock::SuccessorCount(block) <= 1 {
                continue;
            }
            let range_2 = InstructionBlock::successors_const(block);
            for successor_id in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
            {
                rt::check!(
                    InstructionBlock::IsDeferred(Self::InstructionBlockAt_const(this, successor_id)),
                    V8_Fatal,
                    c"InstructionBlockAt(successor_id)->IsDeferred()"
                );
            }
        }
    }

    pub unsafe fn ValidateDeferredBlockEntryPaths(this: *const Self) {
        // If a deferred block has multiple predecessors, they have to
        // all be deferred. Otherwise, we can run into a situation where a range
        // that spills only in deferred blocks inserts its spill in the block, but
        // other ranges need moves inserted by ResolveControlFlow in the predecessors,
        // which may clobber the register of this range.
        let range_1 = Self::instruction_blocks(this);
        for at_1 in rt::each(
            ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
            ZoneVector::<*mut InstructionBlock>::end_const(range_1),
        ) {
            let block = *at_1 as *const InstructionBlock;
            if !InstructionBlock::IsDeferred(block) || InstructionBlock::PredecessorCount(block) <= 1 {
                continue;
            }
            let range_2 = InstructionBlock::predecessors_const(block);
            for predecessor_id in
                rt::values(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2))
            {
                rt::check!(
                    InstructionBlock::IsDeferred(Self::InstructionBlockAt_const(this, predecessor_id)),
                    V8_Fatal,
                    c"InstructionBlockAt(predecessor_id)->IsDeferred()"
                );
            }
        }
    }

    pub unsafe fn ValidateSSA(this: *const Self) {
        // TODO(mtrofin): We could use a local zone here instead.
        rt::local!(definitions, BitVector);
        BitVector::ctor_i32(definitions, Self::VirtualRegisterCount(this), Self::zone(this));
        for at_1 in rt::each(Self::begin(this), Self::end(this)) {
            let instruction = *at_1 as *const Instruction;
            let mut i: usize = 0;
            while i < Instruction::OutputCount(instruction) {
                let output = Instruction::OutputAt_const(instruction, i);
                let vreg: i32 = if (*output).IsConstant() {
                    (*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(output)).virtual_register()
                } else {
                    (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(output)).virtual_register()
                };
                rt::check!(!BitVector::Contains(definitions, vreg), V8_Fatal, c"!definitions.Contains(vreg)");
                BitVector::Add(definitions, vreg);
                i = i.wrapping_add(1);
            }
        }
    }

    /// Puts the deferred blocks last and may rotate loops.
    pub unsafe fn ComputeAssemblyOrder(this: *mut Self) {
        let mut ao: i32 = 0;
        let invalid = RpoNumber::Invalid();
        (*this).ao_blocks_ = Zone::AllocateArray::<ZoneVector<*mut InstructionBlock>>(Self::zone(this), 1);
        rt::new_at((*this).ao_blocks_, ZoneVector::<*mut InstructionBlock>::new(Self::zone(this)));
        ZoneVector::<*mut InstructionBlock>::internal_reserve_usize_5e1d3(
            (*this).ao_blocks_,
            ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks_),
        );
        // Place non-deferred blocks.
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin((*this).instruction_blocks_),
            ZoneVector::<*mut InstructionBlock>::end((*this).instruction_blocks_),
        ) {
            if InstructionBlock::IsDeferred(block) {
                // skip deferred blocks.
                continue;
            }
            if InstructionBlock::ao_number(block).op_ne(invalid) {
                // loop rotated.
                continue;
            }
            if InstructionBlock::IsLoopHeader(block) {
                let mut header_align = true;
                if (*v8_flags.p()).turbo_loop_rotation.to_bool() {
                    // Perform loop rotation for non-deferred loops.
                    let loop_end = *ZoneVector::<*mut InstructionBlock>::at(
                        (*this).instruction_blocks_,
                        InstructionBlock::loop_end(block).ToSize().wrapping_sub(1),
                    );
                    // Ignore deferred loop ends
                    // ends with goto
                    // not a degenerate infinite loop
                    if !InstructionBlock::IsDeferred(loop_end)
                        && InstructionBlock::SuccessorCount(loop_end) == 1
                        && loop_end != block
                    {
                        // If the last block has an unconditional jump back to the header,
                        // then move it to be in front of the header in the assembly order.
                        InstructionBlock::set_ao_number(loop_end, RpoNumber::FromInt(ao));
                        ao = ao.wrapping_add(1);
                        ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf(
                            (*this).ao_blocks_,
                            &raw const loop_end,
                        );
                        // This block will be the new machine-level loop header, so align
                        // this block instead of the loop header block.
                        InstructionBlock::set_align_loop_headers(loop_end, true);
                        header_align = false;
                    }
                }
                InstructionBlock::set_align_loop_headers(block, header_align);
            }
            if InstructionBlock::loop_header(block).IsValid() {
                if InstructionBlock::IsTableSwitchTarget(block) {
                    InstructionBlock::set_align_switch_targets(block, true);
                } else {
                    // If this block has no fallthrough predecessors then it can only be
                    // accessed via a jump.
                    let mut ao_pred_block =
                        InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::back((*this).ao_blocks_));
                    if none_of_RpoNumber_ptr_Lambda(
                        ZoneVector::<RpoNumber>::begin(InstructionBlock::predecessors(block)),
                        ZoneVector::<RpoNumber>::end(InstructionBlock::predecessors(block)),
                        InstructionSequence_ComputeAssemblyOrder_Lambda { ao_pred_block: &raw mut ao_pred_block },
                    ) {
                        InstructionBlock::set_align_branch_targets(block, true);
                    }
                }
            }
            InstructionBlock::set_ao_number(block, RpoNumber::FromInt(ao));
            ao = ao.wrapping_add(1);
            ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf((*this).ao_blocks_, &raw const block);
        }
        // Add all leftover (deferred) blocks.
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin((*this).instruction_blocks_),
            ZoneVector::<*mut InstructionBlock>::end((*this).instruction_blocks_),
        ) {
            if InstructionBlock::ao_number(block).op_eq(invalid) {
                InstructionBlock::set_ao_number(block, RpoNumber::FromInt(ao));
                ao = ao.wrapping_add(1);
                ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf((*this).ao_blocks_, &raw const block);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequence_ComputeAssemblyOrder_Lambda {
    pub ao_pred_block: *mut RpoNumber,
}

impl InstructionSequence_ComputeAssemblyOrder_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: RpoNumber) -> bool { pred.op_eq(*(*this).ao_pred_block) }
}

impl InstructionSequence {
    pub unsafe fn RecomputeAssemblyOrderForTesting(this: *mut Self) {
        let invalid = RpoNumber::Invalid();
        for block in rt::values(
            ZoneVector::<*mut InstructionBlock>::begin((*this).instruction_blocks_),
            ZoneVector::<*mut InstructionBlock>::end((*this).instruction_blocks_),
        ) {
            InstructionBlock::set_ao_number(block, invalid);
        }
        Self::ComputeAssemblyOrder(this);
    }

    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        instruction_zone: *mut Zone,
        instruction_blocks: *mut ZoneVector<*mut InstructionBlock>,
    ) {
        (*this).isolate_ = isolate;
        (*this).zone_ = instruction_zone;
        (*this).instruction_blocks_ = instruction_blocks;
        (*this).ao_blocks_ = std::ptr::null_mut::<ZoneVector<*mut InstructionBlock>>();
        ZoneAbslFlatHashMap_ae9c::internal_ctor_Zone_ptr_usize_7159a(
            &raw mut (*this).source_positions_,
            Self::zone(this),
            ZoneVector::<*mut InstructionBlock>::size(instruction_blocks).wrapping_mul(2),
        );
        ConstantMap::ctor_Zone_ptr(&raw mut (*this).constants_, Self::zone(this), 256);
        (*this).immediates_ = ZoneVector::<Constant>::new(Self::zone(this));
        (*this).rpo_immediates_ = ZoneVector::<RpoNumber>::internal_new_usize_Zone_ptr_39ddf(
            ZoneVector::<*mut InstructionBlock>::size(instruction_blocks),
            Self::zone(this),
        );
        (*this).instructions_ = ZoneVector::<*mut Instruction>::new(Self::zone(this));
        (*this).instruction_permutation_ = ZoneVector::<*mut Instruction>::new(Self::zone(this));
        (*this).next_virtual_register_ = 0;
        (*this).reference_maps_ = ZoneVector::<*mut ReferenceMap>::new(Self::zone(this));
        (*this).representations_ = ZoneVector::<u8>::new(Self::zone(this));
        (*this).representation_mask_ = 0;
        (*this).deoptimization_entries_ = ZoneVector::<DeoptimizationEntry>::new(Self::zone(this));
        (*this).current_block_ = std::ptr::null_mut::<InstructionBlock>();
        Self::ComputeAssemblyOrder(this);
    }

    pub unsafe fn NextVirtualRegister(this: *mut Self) -> i32 {
        let virtual_register = (*this).next_virtual_register_;
        (*this).next_virtual_register_ = virtual_register.wrapping_add(1);
        let _cmp = CmpNEImpl_i32_i32(virtual_register, InstructionOperand::kInvalidVirtualRegister);
        rt::check!(_cmp, V8_Fatal, c"virtual_register != InstructionOperand::kInvalidVirtualRegister");
        virtual_register
    }

    pub unsafe fn GetBlockStart(this: *const Self, rpo: RpoNumber) -> *mut Instruction {
        let block = Self::InstructionBlockAt_const(this, rpo);
        Self::InstructionAt(this, InstructionBlock::code_start(block))
    }

    pub unsafe fn StartBlock(this: *mut Self, rpo: RpoNumber) {
        (*this).current_block_ = Self::InstructionBlockAt(this, rpo);
        let code_start = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_) as i32;
        InstructionBlock::set_code_start((*this).current_block_, code_start);
    }

    pub unsafe fn EndBlock(this: *mut Self, rpo: RpoNumber) {
        let end = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_) as i32;
        rt::check!(
            InstructionBlock::code_start((*this).current_block_) >= 0
                && InstructionBlock::code_start((*this).current_block_) < end,
            V8_Fatal,
            c"current_block_->code_start() >= 0 && current_block_->code_start() < end"
        );
        InstructionBlock::set_code_end((*this).current_block_, end);
        (*this).current_block_ = std::ptr::null_mut::<InstructionBlock>();
    }

    pub unsafe fn EndBlock_Instruction_ptr(this: *mut Self, rpo: RpoNumber, terminator: *mut Instruction) {
        Self::AddInstruction(this, terminator);
        Self::EndBlock(this, rpo);
    }

    /// Used by the instruction selector while adding instructions.
    pub unsafe fn AddInstruction(this: *mut Self, instr: *mut Instruction) -> i32 {
        let index = ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_) as i32;
        Instruction::set_block(instr, (*this).current_block_);
        ZoneVector::<*mut Instruction>::internal_push_back_T_8c5cf(&raw mut (*this).instructions_, &raw const instr);
        if Instruction::NeedsReferenceMap(instr) {
            let reference_map =
                Zone::internal_New_T_102_41a51::<ReferenceMap>(Self::zone(this), ReferenceMap::new(Self::zone(this)));
            ReferenceMap::set_instruction_position(reference_map, index);
            Instruction::set_reference_map(instr, reference_map);
            ZoneVector::<*mut ReferenceMap>::internal_push_back_T_8c5cf(
                &raw mut (*this).reference_maps_,
                &raw const reference_map,
            );
        }
        index
    }
}

pub unsafe fn FilterRepresentation(rep: MachineRepresentation) -> MachineRepresentation {
    match rep {
        machine_representation::kBit | machine_representation::kWord8 | machine_representation::kWord16 => {
            return InstructionSequence::DefaultRepresentation();
        }
        machine_representation::kFloat16 => return machine_representation::kFloat32,
        machine_representation::kWord32
        | machine_representation::kWord64
        | machine_representation::kTaggedSigned
        | machine_representation::kTaggedPointer
        | machine_representation::kTagged
        | machine_representation::kFloat32
        | machine_representation::kFloat64
        | machine_representation::kSimd128
        | machine_representation::kSimd256
        | machine_representation::kCompressedPointer
        | machine_representation::kCompressed
        | machine_representation::kProtectedPointer
        | machine_representation::kSandboxedPointer => return rep,
        machine_representation::kNone
        | machine_representation::kMapWord
        | machine_representation::kTrustedPointer
        | machine_representation::kFloat16RawBits => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl InstructionSequence {
    pub unsafe fn GetRepresentation(this: *const Self, virtual_register: i32) -> MachineRepresentation {
        if virtual_register >= ZoneVector::<u8>::size(&raw const (*this).representations_) as i32 {
            return Self::DefaultRepresentation();
        }
        *ZoneVector::<u8>::op_index_const(&raw const (*this).representations_, virtual_register as usize)
    }

    pub unsafe fn MarkAsRepresentation(this: *mut Self, mut rep: MachineRepresentation, virtual_register: i32) {
        if virtual_register >= ZoneVector::<u8>::size(&raw const (*this).representations_) as i32 {
            ZoneVector::<u8>::resize_T(
                &raw mut (*this).representations_,
                Self::VirtualRegisterCount(this) as usize,
                &Self::DefaultRepresentation(),
            );
        }
        rep = FilterRepresentation(rep);
        *ZoneVector::<u8>::op_index(&raw mut (*this).representations_, virtual_register as usize) = rep;
        (*this).representation_mask_ |= RepresentationBit(rep);
    }

    pub unsafe fn AddDeoptimizationEntry(
        this: *mut Self,
        descriptor: *mut FrameStateDescriptor,
        kind: DeoptimizeKind,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: *const FeedbackSource,
    ) -> i32 {
        let deoptimization_id =
            ZoneVector::<DeoptimizationEntry>::size(&raw const (*this).deoptimization_entries_) as i32;
        ZoneVector::<DeoptimizationEntry>::internal_push_back_T_687cb(
            &raw mut (*this).deoptimization_entries_,
            &mut DeoptimizationEntry::new(descriptor, kind, reason, node_id, *feedback),
        );
        deoptimization_id
    }

    pub unsafe fn GetDeoptimizationEntry(this: *mut Self, state_id: i32) -> *const DeoptimizationEntry {
        ZoneVector::<DeoptimizationEntry>::op_index(&raw mut (*this).deoptimization_entries_, state_id as usize)
    }

    pub unsafe fn InputRpo(this: *mut Self, instr: *mut Instruction, index: usize) -> RpoNumber {
        let operand = Instruction::InputAt(instr, index);
        let constant: Constant = if (*operand).IsImmediate() {
            Self::GetImmediate(this, ImmediateOperand::compiler_cast_InstructionOperand_ptr_f8844(operand))
        } else {
            Self::GetConstant(
                this,
                (*ConstantOperand::compiler_cast_InstructionOperand_ptr_50454(operand)).virtual_register(),
            )
        };
        constant.ToRpoNumber()
    }

    pub unsafe fn GetSourcePosition(this: *const Self, instr: *const Instruction, result: *mut SourcePosition) -> bool {
        let it = raw_hash_set_026a::container_internal_find_T_const_3522_352d9(
            &raw const (*this).source_positions_.base.base.base,
            &raw const instr,
        );
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_67755::<
            FlatHashMapPolicy<*const Instruction, SourcePosition>,
            HashEq_Hash<*const Instruction>,
            HashEq_Eq<*const Instruction>,
            pair<*const Instruction, SourcePosition>,
            map_slot_type<*const Instruction, SourcePosition>,
        >(
            &raw const it,
            &raw_hash_set_026a::end_const::<map_slot_type<*const Instruction, SourcePosition>>(
                &raw const (*this).source_positions_.base.base.base,
            ),
        ) {
            return false;
        }
        *result = (*raw_hash_set_026a_const_iterator::op_arrow(&raw const it)).second;
        true
    }

    pub unsafe fn SetSourcePosition(this: *mut Self, instr: *const Instruction, value: SourcePosition) {
        raw_hash_set_026a::insert_pair_d9f1_ref(
            &raw mut (*this).source_positions_.base.base.base,
            &mut __Cr_make_pair_T_T_525_9be21::<*const Instruction, SourcePosition>(instr, value),
        );
    }

    /// APIs to aid debugging. For general-stream APIs, use operator<<.
    pub unsafe fn Print(this: *const Self) {
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_04b7(t_1.live(), this) as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }

    pub unsafe fn PrintBlock(this: *const Self, block_id: i32) {
        let rpo = RpoNumber::FromInt(block_id);
        let block = Self::InstructionBlockAt_const(this, rpo);
        rt::check!(InstructionBlock::rpo_number(block).op_eq(rpo), V8_Fatal, c"block->rpo_number() == rpo");
        {
            rt::temp!(t_1, StdoutStream);
            StdoutStream::ctor(t_1.p());
            ostream::__Cr_op_shl_fn_54236(
                op_shl_StdoutStream_f437(t_1.live(), &PrintableInstructionBlock { block_: block, code_: this })
                    as *mut ostream,
                Some(endl_i8_char_traits_i8),
            );
        }
    }
}

pub static InstructionSequence_registerConfigurationForTesting_: rt::Global<*const RegisterConfiguration> =
    rt::Global::new(std::ptr::null::<RegisterConfiguration>());

impl InstructionSequence {
    pub unsafe fn RegisterConfigurationForTesting() -> *const RegisterConfiguration {
        *InstructionSequence_registerConfigurationForTesting_.p()
    }

    pub unsafe fn SetRegisterConfigurationForTesting(regConfig: *const RegisterConfiguration) {
        *InstructionSequence_registerConfigurationForTesting_.p() = regConfig;
        *GetRegConfig.p() = Some(Self::RegisterConfigurationForTesting);
    }
}

pub unsafe fn GetConservativeFrameSizeInBytes(
    type_: FrameStateType,
    parameters_count: usize,
    locals_count: usize,
    bailout_id: BytecodeOffset,
    wasm_liftoff_frame_size: u32,
) -> usize {
    match type_ {
        frame_state_type::kUnoptimizedFunction => {
            let info = UnoptimizedFrameInfo::Conservative(parameters_count as i32, locals_count as i32);
            return info.frame_size_in_bytes() as usize;
        }
        frame_state_type::kInlinedExtraArguments => {
            // The inlined extra arguments frame state is only used in the deoptimizer
            // and does not occupy any extra space in the stack.
            // Check out the design doc:
            // https://docs.google.com/document/d/150wGaUREaZI6YWqOQFD5l2mWQXaPbbZjcAIJLOFrzMs/edit
            // We just need to account for the additional parameters we might push
            // here.
            return UnoptimizedFrameInfo::GetStackSizeForAdditionalArguments(parameters_count as i32) as usize;
        }
        frame_state_type::kWasmInlinedIntoJS | frame_state_type::kConstructCreateStub => {
            let info = ConstructStubFrameInfo::Conservative(parameters_count as i32);
            return info.frame_size_in_bytes() as usize;
        }
        frame_state_type::kConstructInvokeStub => {
            return FastConstructStubFrameInfo::Conservative().frame_size_in_bytes() as usize;
        }
        frame_state_type::kBuiltinContinuation
        | frame_state_type::kJSToWasmBuiltinContinuation
        | frame_state_type::kJavaScriptBuiltinContinuation
        | frame_state_type::kJavaScriptBuiltinContinuationWithCatch => {
            let config = RegisterConfiguration::Default_();
            let info = BuiltinContinuationFrameInfo::Conservative(
                parameters_count as i32,
                &Builtins::CallInterfaceDescriptorFor(Builtins::GetBuiltinFromBytecodeOffset(bailout_id)),
                config,
            );
            return BuiltinContinuationFrameInfo::frame_size_in_bytes(&raw const info) as usize;
        }
        frame_state_type::kLiftoffFunction => return wasm_liftoff_frame_size as usize,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn GetTotalConservativeFrameSizeInBytes(
    type_: FrameStateType,
    parameters_count: usize,
    locals_count: usize,
    bailout_id: BytecodeOffset,
    wasm_liftoff_frame_size: u32,
    outer_state: *mut FrameStateDescriptor,
) -> usize {
    let outer_total_conservative_frame_size_in_bytes: usize = if outer_state.is_null() {
        0
    } else {
        FrameStateDescriptor::total_conservative_frame_size_in_bytes(outer_state)
    };
    GetConservativeFrameSizeInBytes(type_, parameters_count, locals_count, bailout_id, wasm_liftoff_frame_size)
        .wrapping_add(outer_total_conservative_frame_size_in_bytes)
}

impl FrameStateDescriptor {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        max_arguments: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        bytecode_array: MaybeHandle<BytecodeArray>,
        outer_state: *mut Self,
        wasm_liftoff_frame_size: u32,
        wasm_function_index: u32,
    ) {
        (*this).type_ = type_;
        (*this).bailout_id_ = bailout_id;
        (*this).frame_state_combine_ = state_combine;
        (*this).parameters_count_ = parameters_count;
        (*this).max_arguments_ = max_arguments;
        (*this).locals_count_ = locals_count;
        (*this).stack_count_ = stack_count;
        (*this).total_conservative_frame_size_in_bytes_ = GetTotalConservativeFrameSizeInBytes(
            type_,
            parameters_count as usize,
            locals_count,
            bailout_id,
            wasm_liftoff_frame_size,
            outer_state,
        );
        (*this).values_ = StateValueList::new(zone);
        (*this).shared_info_ = shared_info;
        (*this).bytecode_array_ = bytecode_array;
        (*this).outer_state_ = outer_state;
        (*this).wasm_function_index_ = wasm_function_index;
    }

    /// The frame height on the stack, in number of slots, as serialized into a
    /// Translation and later used by the deoptimizer. Does *not* include
    /// information from the chain of outer states. Unlike |GetSize| this does not
    /// always include parameters, locals, and stack slots; instead, the returned
    /// slot kinds depend on the frame type.
    pub unsafe fn GetHeight(this: *const Self) -> usize {
        match Self::type_(this) {
            frame_state_type::kUnoptimizedFunction => {
                // The accumulator is *not* included.
                return Self::locals_count(this);
            }
            frame_state_type::kBuiltinContinuation
            | frame_state_type::kJSToWasmBuiltinContinuation
            | frame_state_type::kWasmInlinedIntoJS => {
                // Custom, non-JS calling convention (that does not have a notion of
                // a receiver or context).
                return Self::parameters_count(this) as usize;
            }
            frame_state_type::kInlinedExtraArguments
            | frame_state_type::kConstructCreateStub
            | frame_state_type::kConstructInvokeStub
            | frame_state_type::kJavaScriptBuiltinContinuation
            | frame_state_type::kJavaScriptBuiltinContinuationWithCatch => {
                // JS linkage. The parameters count
                // - includes the receiver (input 1 in CreateArtificialFrameState, and
                //   passed as part of stack parameters to
                //   CreateJavaScriptBuiltinContinuationFrameState), and
                // - does *not* include the context.
                return Self::parameters_count(this) as usize;
            }
            frame_state_type::kLiftoffFunction => {
                return Self::locals_count(this).wrapping_add(Self::parameters_count(this) as usize);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetSize(this: *const Self) -> usize {
        ((if Self::HasClosure(this) { 1i32 } else { 0i32 }).wrapping_add(Self::parameters_count(this) as i32) as usize)
            .wrapping_add(Self::locals_count(this))
            .wrapping_add(Self::stack_count(this))
            .wrapping_add(if Self::HasContext(this) { 1i32 } else { 0i32 } as usize)
    }

    pub unsafe fn GetTotalSize(this: *const Self) -> usize {
        let mut total_size: usize = 0;
        let mut iter = this;
        while !iter.is_null() {
            total_size = total_size.wrapping_add(Self::GetSize(iter));
            iter = (*iter).outer_state_;
        }
        total_size
    }

    pub unsafe fn GetFrameCount(this: *const Self) -> usize {
        let mut count: usize = 0;
        let mut iter = this;
        while !iter.is_null() {
            count = count.wrapping_add(1);
            iter = (*iter).outer_state_;
        }
        count
    }

    pub unsafe fn GetJSFrameCount(this: *const Self) -> usize {
        let mut count: usize = 0;
        let mut iter = this;
        while !iter.is_null() {
            if FrameStateFunctionInfo::IsJSFunctionType((*iter).type_) {
                count = count.wrapping_add(1);
            }
            iter = (*iter).outer_state_;
        }
        count
    }
}

impl JSToWasmFrameStateDescriptor {
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        type_: FrameStateType,
        bailout_id: BytecodeOffset,
        state_combine: OutputFrameStateCombine,
        parameters_count: u16,
        locals_count: usize,
        stack_count: usize,
        shared_info: MaybeHandle<SharedFunctionInfo>,
        outer_state: *mut FrameStateDescriptor,
        wasm_signature: *const CanonicalSig,
    ) {
        FrameStateDescriptor::ctor(
            this as *mut FrameStateDescriptor,
            zone,
            type_,
            bailout_id,
            state_combine,
            parameters_count,
            0,
            locals_count,
            stack_count,
            shared_info,
            MaybeHandle::<BytecodeArray>::new(),
            outer_state,
            u32::MAX,
            u32::MAX,
        );
        (*this).return_kind_ = WasmReturnTypeFromSignature(wasm_signature);
    }
}

pub unsafe fn op_shl_RpoNumber_ref(os: *mut ostream, rpo: *const RpoNumber) -> *mut ostream {
    ostream::op_shl_usize(os, (*rpo).ToSize())
}

pub unsafe fn op_shl_InstructionSequence_ref(os: *mut ostream, code: *const InstructionSequence) -> *mut ostream {
    let mut i: usize = 0;
    while i < ZoneVector::<Constant>::size(&raw const (*code).immediates_) {
        let constant = *ZoneVector::<Constant>::op_index_const(&raw const (*code).immediates_, i);
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c"IMM#".as_ptr()), i),
                    c": ".as_ptr(),
                ),
                &raw const constant,
            ),
            c"\n".as_ptr(),
        );
        i = i.wrapping_add(1);
    }
    let mut n: i32 = 0;
    let mut it = unordered_map_i32_Constant_58c4::begin_const(&raw const (*code).constants_.base);
    while !__Cr_op_eq_T_T_7a4cb::<i32, Constant>(
        it,
        unordered_map_i32_Constant_58c4::end_const(&raw const (*code).constants_.base),
    ) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(os, c"CST#".as_ptr()), n),
                            c": v".as_ptr(),
                        ),
                        (*it.op_arrow()).first,
                    ),
                    c" = ".as_ptr(),
                ),
                &raw const (*it.op_arrow()).second,
            ),
            c"\n".as_ptr(),
        );
        n = n.wrapping_add(1);
        __hash_map_const_iterator::<__hash_const_iterator<*mut __hash_node_baea>>::op_inc(&raw mut it);
    }
    let mut i: i32 = 0;
    while i < InstructionSequence::InstructionBlockCount(code) {
        let block = InstructionSequence::InstructionBlockAt_const(code, RpoNumber::FromInt(i));
        op_shl_PrintableInstructionBlock_ref(os, &PrintableInstructionBlock { block_: block, code_: code });
        i = i.wrapping_add(1);
    }
    os
}

pub unsafe fn op_shl_StateValueKind(os: *mut ostream, kind: StateValueKind) -> *mut ostream {
    match kind {
        state_value_kind::kArgumentsElements => return op_shl_char_traits_i8_i8_ptr(os, c"ArgumentsElements".as_ptr()),
        state_value_kind::kArgumentsLength => return op_shl_char_traits_i8_i8_ptr(os, c"ArgumentsLength".as_ptr()),
        state_value_kind::kRestLength => return op_shl_char_traits_i8_i8_ptr(os, c"RestLength".as_ptr()),
        state_value_kind::kPlain => return op_shl_char_traits_i8_i8_ptr(os, c"Plain".as_ptr()),
        state_value_kind::kOptimizedOut => return op_shl_char_traits_i8_i8_ptr(os, c"OptimizedOut".as_ptr()),
        state_value_kind::kNestedObject => return op_shl_char_traits_i8_i8_ptr(os, c"NestedObject".as_ptr()),
        state_value_kind::kDuplicate => return op_shl_char_traits_i8_i8_ptr(os, c"Duplicate".as_ptr()),
        state_value_kind::kStringConcat => return op_shl_char_traits_i8_i8_ptr(os, c"StringConcat".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl StateValueDescriptor {
    pub unsafe fn Print(this: *const Self, os: *mut ostream) {
        crate::src::codegen::machine_type::op_shl(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_StateValueKind(op_shl_char_traits_i8_i8_ptr(os, c"kind=".as_ptr()), (*this).kind_),
                c", type=".as_ptr(),
            ),
            (*this).type_,
        );
        if (*this).kind_ == state_value_kind::kDuplicate || (*this).kind_ == state_value_kind::kNestedObject {
            ostream::op_shl_usize(op_shl_char_traits_i8_i8_ptr(os, c", id=".as_ptr()), (*this).id_);
        } else if (*this).kind_ == state_value_kind::kArgumentsElements {
            op_shl_CreateArgumentsType(
                op_shl_char_traits_i8_i8_ptr(os, c", args_type=".as_ptr()),
                *(*this).args_type_(),
            );
        }
    }
}

// MSVC on x86 has issues with ALIGNAS(8) on InstructionOperand, but does
// align the object to 8 bytes anyway (covered by a static assert below).
// See crbug.com/v8/10796

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperand {
    pub value_: usize,
}

impl InstructionOperand {
    pub const kInvalidVirtualRegister: i32 = -1;
}

pub type InstructionOperand_Kind = u32;
impl InstructionOperand {
    pub const INVALID: InstructionOperand_Kind = 0;
    pub const UNALLOCATED: InstructionOperand_Kind = 1;
    pub const CONSTANT: InstructionOperand_Kind = 2;
    pub const IMMEDIATE: InstructionOperand_Kind = 3;
    pub const PENDING: InstructionOperand_Kind = 4;
    /// Location operand kinds.
    pub const ALLOCATED: InstructionOperand_Kind = 5;
    pub const FIRST_LOCATION_OPERAND_KIND: InstructionOperand_Kind = Self::ALLOCATED;

    #[inline]
    pub unsafe fn new() -> Self { Self::new_Kind(Self::INVALID) }

    #[inline]
    pub unsafe fn kind(self) -> InstructionOperand_Kind {
        BitField_u32_0_3_usize::base_decode_usize_aee8f::<
            { BitField_u32_0_3_usize::base_kMask_6fa5f },
            { base_kShift_185f4 },
        >(self.value_)
    }

    #[inline]
    pub unsafe fn IsInvalid(self) -> bool { self.kind() == Self::INVALID }

    /// UnallocatedOperands are place-holder operands created before register
    /// allocation. They later are assigned registers and become AllocatedOperands.
    #[inline]
    pub unsafe fn IsUnallocated(self) -> bool {
        // UnallocatedOperands are place-holder operands created before register
        // allocation. They later are assigned registers and become AllocatedOperands.
        self.kind() == Self::UNALLOCATED
    }

    /// Constant operands participate in register allocation. They are allocated to
    /// registers but have a special "spilling" behavior. When a ConstantOperand
    /// value must be rematerialized, it is loaded from an immediate constant
    /// rather from an unspilled slot.
    #[inline]
    pub unsafe fn IsConstant(self) -> bool {
        // Constant operands participate in register allocation. They are allocated to
        // registers but have a special "spilling" behavior. When a ConstantOperand
        // value must be rematerialized, it is loaded from an immediate constant
        // rather from an unspilled slot.
        self.kind() == Self::CONSTANT
    }

    /// ImmediateOperands do not participate in register allocation and are only
    /// embedded directly in instructions, e.g. small integers and on some
    /// platforms Objects.
    #[inline]
    pub unsafe fn IsImmediate(self) -> bool {
        // ImmediateOperands do not participate in register allocation and are only
        // embedded directly in instructions, e.g. small integers and on some
        // platforms Objects.
        self.kind() == Self::IMMEDIATE
    }

    /// PendingOperands are pending allocation during register allocation and
    /// shouldn't be seen elsewhere. They chain together multiple operators that
    /// will be replaced together with the same value when finalized.
    #[inline]
    pub unsafe fn IsPending(self) -> bool {
        // PendingOperands are pending allocation during register allocation and
        // shouldn't be seen elsewhere. They chain together multiple operators that
        // will be replaced together with the same value when finalized.
        self.kind() == Self::PENDING
    }

    /// AllocatedOperands are registers or stack slots that are assigned by the
    /// register allocator and are always associated with a virtual register.
    #[inline]
    pub unsafe fn IsAllocated(self) -> bool {
        // AllocatedOperands are registers or stack slots that are assigned by the
        // register allocator and are always associated with a virtual register.
        self.kind() == Self::ALLOCATED
    }

    #[inline]
    pub unsafe fn New_AllocatedOperand(zone: *mut Zone, op: *const AllocatedOperand) -> *mut AllocatedOperand {
        Zone::internal_New_T_102_41a51::<AllocatedOperand>(zone, *op)
    }

    #[inline]
    pub unsafe fn ReplaceWith(dest: *mut Self, src: *const Self) { *dest = *src; }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        if (*this).IsPending() {
            // Pending operands are only equal if they are the same operand.
            return this == that;
        }
        (*this).value_ == (*that).value_
    }

    #[inline]
    pub unsafe fn Compare(self, that: Self) -> bool { self.value_ < that.value_ }

    #[inline]
    pub unsafe fn EqualsCanonicalized(this: *const Self, that: *const Self) -> bool {
        if (*this).IsPending() {
            // Pending operands can't be canonicalized, so just compare for equality.
            return Self::Equals(this, that);
        }
        Self::GetCanonicalizedValue(this) == Self::GetCanonicalizedValue(that)
    }

    #[inline]
    pub unsafe fn CompareCanonicalized(this: *const Self, that: *const Self) -> bool {
        Self::GetCanonicalizedValue(this) < Self::GetCanonicalizedValue(that)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool { Self::Equals(this, other) }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: *const Self) -> bool { !Self::Equals(this, other) }

    #[inline]
    pub unsafe fn new_Kind(kind: InstructionOperand_Kind) -> Self {
        Self { value_: BitField_u32_0_3_usize::base_encode_T_98db5::<{ base_kShift_185f4 }>(kind) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnallocatedOperand {
    pub base: InstructionOperand,
}

pub type UnallocatedOperand_BasicPolicy = u32;
impl UnallocatedOperand {
    pub const FIXED_SLOT: UnallocatedOperand_BasicPolicy = 0;
    pub const EXTENDED_POLICY: UnallocatedOperand_BasicPolicy = 1;
}

pub type UnallocatedOperand_ExtendedPolicy = u32;
impl UnallocatedOperand {
    pub const NONE: UnallocatedOperand_ExtendedPolicy = 0;
    pub const REGISTER_OR_SLOT: UnallocatedOperand_ExtendedPolicy = 1;
    pub const REGISTER_OR_SLOT_OR_CONSTANT: UnallocatedOperand_ExtendedPolicy = 2;
    pub const FIXED_REGISTER: UnallocatedOperand_ExtendedPolicy = 3;
    pub const FIXED_FP_REGISTER: UnallocatedOperand_ExtendedPolicy = 4;
    pub const MUST_HAVE_REGISTER: UnallocatedOperand_ExtendedPolicy = 5;
    pub const MUST_HAVE_SLOT: UnallocatedOperand_ExtendedPolicy = 6;
    pub const SAME_AS_INPUT: UnallocatedOperand_ExtendedPolicy = 7;
}

/// Lifetime of operand inside the instruction.
pub type UnallocatedOperand_Lifetime = u32;
impl UnallocatedOperand {
    /// USED_AT_START operand is guaranteed to be live only at instruction start.
    /// The register allocator is free to assign the same register to some other
    /// operand used inside instruction (i.e. temporary or output).
    pub const USED_AT_START: UnallocatedOperand_Lifetime = 0;
    /// USED_AT_END operand is treated as live until the end of instruction.
    /// This means that register allocator will not reuse its register for any
    /// other operand inside instruction.
    pub const USED_AT_END: UnallocatedOperand_Lifetime = 1;

    #[inline]
    pub unsafe fn new_ExtendedPolicy_i32(policy: UnallocatedOperand_ExtendedPolicy, virtual_register: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value_ |= BitField_BasicPolicy_35_1_usize::base_encode_T_98db5::<
            { BitField_BasicPolicy_35_1_usize::base_kShift_24a84 },
        >(Self::EXTENDED_POLICY);
        this.base.value_ |= BitField_ExtendedPolicy_36_3_usize::base_encode_T_98db5::<{ base_kShift_fd766 }>(policy);
        this.base.value_ |= BitField_Lifetime_39_1_usize::base_encode_T_98db5::<
            { BitField_Lifetime_39_1_usize::base_kShift_945de },
        >(Self::USED_AT_END);
        this
    }

    #[inline]
    pub unsafe fn new_i32_i32(virtual_register: i32, input_index: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value_ |= BitField_BasicPolicy_35_1_usize::base_encode_T_98db5::<
            { BitField_BasicPolicy_35_1_usize::base_kShift_24a84 },
        >(Self::EXTENDED_POLICY);
        this.base.value_ |=
            BitField_ExtendedPolicy_36_3_usize::base_encode_T_98db5::<{ base_kShift_fd766 }>(Self::SAME_AS_INPUT);
        this.base.value_ |= BitField_Lifetime_39_1_usize::base_encode_T_98db5::<
            { BitField_Lifetime_39_1_usize::base_kShift_945de },
        >(Self::USED_AT_END);
        this.base.value_ |= BitField_i32_50_3_usize::base_encode_i32_439fb::<
            { BitField_i32_50_3_usize::base_kMax_a03ab },
            { base_kShift_8e83e },
        >(input_index);
        this
    }

    #[inline]
    pub unsafe fn new_BasicPolicy(policy: UnallocatedOperand_BasicPolicy, index: i32, virtual_register: i32) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value_ |= BitField_BasicPolicy_35_1_usize::base_encode_T_98db5::<
            { BitField_BasicPolicy_35_1_usize::base_kShift_24a84 },
        >(policy);
        this.base.value_ |= (index as usize).wrapping_shl(base_kShift_fd766 as u32);
        this
    }

    #[inline]
    pub unsafe fn new_ExtendedPolicy_i32_i32(
        policy: UnallocatedOperand_ExtendedPolicy,
        index: i32,
        virtual_register: i32,
    ) -> Self {
        Self::new_ExtendedPolicy_i32_Lifetime_i32(policy, index, Self::USED_AT_END, virtual_register)
    }

    #[inline]
    pub unsafe fn new_ExtendedPolicy_i32_Lifetime_i32(
        policy: UnallocatedOperand_ExtendedPolicy,
        index: i32,
        lifetime: UnallocatedOperand_Lifetime,
        virtual_register: i32,
    ) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value_ |= BitField_BasicPolicy_35_1_usize::base_encode_T_98db5::<
            { BitField_BasicPolicy_35_1_usize::base_kShift_24a84 },
        >(Self::EXTENDED_POLICY);
        this.base.value_ |= BitField_ExtendedPolicy_36_3_usize::base_encode_T_98db5::<{ base_kShift_fd766 }>(policy);
        this.base.value_ |= BitField_Lifetime_39_1_usize::base_encode_T_98db5::<
            { BitField_Lifetime_39_1_usize::base_kShift_945de },
        >(lifetime);
        this.base.value_ |= BitField_i32_41_6_usize::base_encode_i32_439fb::<
            { BitField_i32_41_6_usize::base_kMax_dcec1 },
            { BitField_i32_41_6_usize::base_kShift_53ad1 },
        >(index);
        this
    }

    #[inline]
    pub unsafe fn new_ExtendedPolicy_Lifetime_i32(
        policy: UnallocatedOperand_ExtendedPolicy,
        lifetime: UnallocatedOperand_Lifetime,
        virtual_register: i32,
    ) -> Self {
        let mut this = Self::new(virtual_register);
        this.base.value_ |= BitField_BasicPolicy_35_1_usize::base_encode_T_98db5::<
            { BitField_BasicPolicy_35_1_usize::base_kShift_24a84 },
        >(Self::EXTENDED_POLICY);
        this.base.value_ |= BitField_ExtendedPolicy_36_3_usize::base_encode_T_98db5::<{ base_kShift_fd766 }>(policy);
        this.base.value_ |= BitField_Lifetime_39_1_usize::base_encode_T_98db5::<
            { BitField_Lifetime_39_1_usize::base_kShift_945de },
        >(lifetime);
        this
    }

    #[inline]
    pub unsafe fn new_i32_i32_i32(reg_id: i32, slot_id: i32, virtual_register: i32) -> Self {
        let mut this = Self::new_ExtendedPolicy_i32_i32(Self::FIXED_REGISTER, reg_id, virtual_register);
        this.base.value_ |=
            BitField_bool_40_1_usize::base_encode_bool_5b717::<{ BitField_bool_40_1_usize::base_kShift_5581c }>(true);
        this.base.value_ |= BitField_i32_47_3_usize::base_encode_i32_439fb::<
            { BitField_i32_47_3_usize::base_kMax_55c27 },
            { BitField_i32_47_3_usize::base_kShift_6bd2e },
        >(slot_id);
        this
    }

    #[inline]
    pub unsafe fn new_UnallocatedOperand_ref(other: Self, virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::new() };
        this.base.value_ = BitField_u32_3_32_usize::base_update_usize_T_b269b::<
            { BitField_u32_3_32_usize::base_kMask_703bd },
            { base_kShift_26d4c },
        >(other.base.value_, virtual_register as u32);
        this
    }

    /// Predicates for the operand policy.
    #[inline]
    pub unsafe fn HasRegisterOrSlotPolicy(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY && self.extended_policy() == Self::REGISTER_OR_SLOT
    }

    #[inline]
    pub unsafe fn HasRegisterOrSlotOrConstantPolicy(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY && self.extended_policy() == Self::REGISTER_OR_SLOT_OR_CONSTANT
    }

    #[inline]
    pub unsafe fn HasFixedPolicy(self) -> bool {
        self.basic_policy() == Self::FIXED_SLOT
            || self.extended_policy() == Self::FIXED_REGISTER
            || self.extended_policy() == Self::FIXED_FP_REGISTER
    }

    #[inline]
    pub unsafe fn HasRegisterPolicy(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY && self.extended_policy() == Self::MUST_HAVE_REGISTER
    }

    #[inline]
    pub unsafe fn HasSlotPolicy(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY && self.extended_policy() == Self::MUST_HAVE_SLOT
    }

    #[inline]
    pub unsafe fn HasSameAsInputPolicy(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY && self.extended_policy() == Self::SAME_AS_INPUT
    }

    #[inline]
    pub unsafe fn HasFixedSlotPolicy(self) -> bool { self.basic_policy() == Self::FIXED_SLOT }

    #[inline]
    pub unsafe fn HasFixedRegisterPolicy(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY && self.extended_policy() == Self::FIXED_REGISTER
    }

    #[inline]
    pub unsafe fn HasFixedFPRegisterPolicy(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY && self.extended_policy() == Self::FIXED_FP_REGISTER
    }

    #[inline]
    pub unsafe fn HasSecondaryStorage(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY
            && self.extended_policy() == Self::FIXED_REGISTER
            && BitField_bool_40_1_usize::base_decode_usize_b947b::<{ BitField_bool_40_1_usize::base_kMask_ee31f }>(
                self.base.value_,
            )
    }

    #[inline]
    pub unsafe fn GetSecondaryStorage(self) -> i32 {
        BitField_i32_47_3_usize::base_decode_usize_0498b::<
            { BitField_i32_47_3_usize::base_kMask_e36f6 },
            { BitField_i32_47_3_usize::base_kShift_6bd2e },
        >(self.base.value_)
    }

    /// [basic_policy]: Distinguish between FIXED_SLOT and all other policies.
    #[inline]
    pub unsafe fn basic_policy(self) -> UnallocatedOperand_BasicPolicy {
        BitField_BasicPolicy_35_1_usize::base_decode_usize_aee8f::<
            { BitField_BasicPolicy_35_1_usize::base_kMask_eac7a },
            { BitField_BasicPolicy_35_1_usize::base_kShift_24a84 },
        >(self.base.value_)
    }

    /// [extended_policy]: Only for non-FIXED_SLOT. The finer-grained policy.
    #[inline]
    pub unsafe fn extended_policy(self) -> UnallocatedOperand_ExtendedPolicy {
        BitField_ExtendedPolicy_36_3_usize::base_decode_usize_aee8f::<
            { BitField_ExtendedPolicy_36_3_usize::base_kMask_53cd9 },
            { base_kShift_fd766 },
        >(self.base.value_)
    }

    #[inline]
    pub unsafe fn input_index(self) -> i32 {
        BitField_i32_50_3_usize::base_decode_usize_0498b::<
            { BitField_i32_50_3_usize::base_kMask_c183b },
            { base_kShift_8e83e },
        >(self.base.value_)
    }

    /// [fixed_slot_index]: Only for FIXED_SLOT.
    #[inline]
    pub unsafe fn fixed_slot_index(self) -> i32 {
        (self.base.value_ as isize).wrapping_shr(base_kShift_fd766 as u32) as i32
    }

    /// [fixed_register_index]: Only for FIXED_REGISTER or FIXED_FP_REGISTER.
    #[inline]
    pub unsafe fn fixed_register_index(self) -> i32 {
        BitField_i32_41_6_usize::base_decode_usize_0498b::<
            { BitField_i32_41_6_usize::base_kMask_8ce36 },
            { BitField_i32_41_6_usize::base_kShift_53ad1 },
        >(self.base.value_)
    }

    /// [virtual_register]: The virtual register ID for this operand.
    #[inline]
    pub unsafe fn virtual_register(self) -> i32 {
        BitField_u32_3_32_usize::base_decode_usize_aee8f::<
            { BitField_u32_3_32_usize::base_kMask_703bd },
            { base_kShift_26d4c },
        >(self.base.value_) as i32
    }

    /// [lifetime]: Only for non-FIXED_SLOT.
    #[inline]
    pub unsafe fn IsUsedAtStart(self) -> bool {
        self.basic_policy() == Self::EXTENDED_POLICY
            && BitField_Lifetime_39_1_usize::base_decode_usize_aee8f::<
                { BitField_Lifetime_39_1_usize::base_kMask_73b99 },
                { BitField_Lifetime_39_1_usize::base_kShift_945de },
            >(self.base.value_)
                == Self::USED_AT_START
    }

    #[inline]
    pub unsafe fn cast_InstructionOperand_ref(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_e45dd(op: *const InstructionOperand) -> *const Self {
        op as *const Self
    }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_cb71e(op: *mut InstructionOperand) -> *mut Self {
        op as *mut Self
    }

    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::new_Kind(InstructionOperand::UNALLOCATED) };
        this.base.value_ |=
            BitField_u32_3_32_usize::base_encode_T_98db5::<{ base_kShift_26d4c }>(virtual_register as u32);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstantOperand {
    pub base: InstructionOperand,
}

impl ConstantOperand {
    #[inline]
    pub unsafe fn new(virtual_register: i32) -> Self {
        let mut this = Self { base: InstructionOperand::new_Kind(InstructionOperand::CONSTANT) };
        this.base.value_ |=
            BitField_u32_3_32_usize::base_encode_T_98db5::<{ base_kShift_26d4c }>(virtual_register as u32);
        this
    }

    #[inline]
    pub unsafe fn virtual_register(self) -> i32 {
        BitField_u32_3_32_usize::base_decode_usize_aee8f::<
            { BitField_u32_3_32_usize::base_kMask_703bd },
            { base_kShift_26d4c },
        >(self.base.value_) as i32
    }

    #[inline]
    pub unsafe fn cast_InstructionOperand_ref(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_df8c0(op: *const InstructionOperand) -> *const Self {
        op as *const Self
    }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_50454(op: *mut InstructionOperand) -> *mut Self {
        op as *mut Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImmediateOperand {
    pub base: InstructionOperand,
}

pub type ImmediateOperand_ImmediateType = u32;
impl ImmediateOperand {
    pub const INLINE_INT32: ImmediateOperand_ImmediateType = 0;
    pub const INLINE_INT64: ImmediateOperand_ImmediateType = 1;
    pub const INDEXED_RPO: ImmediateOperand_ImmediateType = 2;
    pub const INDEXED_IMM: ImmediateOperand_ImmediateType = 3;

    #[inline]
    pub unsafe fn new(type_: ImmediateOperand_ImmediateType, value: i32) -> Self {
        let mut this = Self { base: InstructionOperand::new_Kind(InstructionOperand::IMMEDIATE) };
        this.base.value_ |= BitField_ImmediateType_3_2_usize::base_encode_T_98db5::<{ base_kShift_26d4c }>(type_);
        this.base.value_ |= (value as usize).wrapping_shl(base_kShift_07636 as u32);
        this
    }

    #[inline]
    pub unsafe fn type_(self) -> ImmediateOperand_ImmediateType {
        BitField_ImmediateType_3_2_usize::base_decode_usize_aee8f::<
            { BitField_ImmediateType_3_2_usize::base_kMask_cd0d1 },
            { base_kShift_26d4c },
        >(self.base.value_)
    }

    #[inline]
    pub unsafe fn inline_int32_value(self) -> i32 {
        (self.base.value_ as isize).wrapping_shr(base_kShift_07636 as u32) as i32
    }

    #[inline]
    pub unsafe fn inline_int64_value(self) -> isize {
        (self.base.value_ as isize).wrapping_shr(base_kShift_07636 as u32)
    }

    #[inline]
    pub unsafe fn indexed_value(self) -> i32 {
        (self.base.value_ as isize).wrapping_shr(base_kShift_07636 as u32) as i32
    }

    #[inline]
    pub unsafe fn cast_InstructionOperand_ref(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_888c7(op: *const InstructionOperand) -> *const Self {
        op as *const Self
    }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_f8844(op: *mut InstructionOperand) -> *mut Self {
        op as *mut Self
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingOperand {
    pub base: InstructionOperand,
}
const _: () = assert!(align_of::<InstructionOperand>() >= (1i32 << PendingOperand::kPointerShift) as usize);

impl PendingOperand {
    #[inline]
    pub unsafe fn next(self) -> *mut Self {
        let shifted_value = BitField_usize_3_61_usize::base_decode_usize_f7343::<
            { BitField_usize_3_61_usize::base_kMask_8cb5c },
            { base_kShift_26d4c },
        >(self.base.value_);
        shifted_value.wrapping_shl(Self::kPointerShift as u32) as *mut Self
    }

    #[inline]
    pub unsafe fn cast(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    /// Operands are uint64_t values and so are aligned to 8 byte boundaries,
    /// therefore we can shift off the bottom three zeros without losing data.
    pub const kPointerShift: usize = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LocationOperand {
    pub base: InstructionOperand,
}

pub type LocationOperand_LocationKind = u32;
impl LocationOperand {
    pub const REGISTER: LocationOperand_LocationKind = 0;
    pub const STACK_SLOT: LocationOperand_LocationKind = 1;

    #[inline]
    pub unsafe fn new(
        operand_kind: InstructionOperand_Kind,
        location_kind: LocationOperand_LocationKind,
        rep: MachineRepresentation,
        index: i32,
    ) -> Self {
        let mut this = Self { base: InstructionOperand::new_Kind(operand_kind) };
        this.base.value_ |=
            BitField_LocationKind_3_1_usize::base_encode_T_98db5::<{ base_kShift_26d4c }>(location_kind);
        this.base.value_ |= BitField_MachineRepresentation_4_8_usize::base_encode_T_5e73d::<{ base_kShift_148a0 }>(rep);
        this.base.value_ |= (index as usize).wrapping_shl(base_kShift_07636 as u32);
        this
    }

    #[inline]
    pub unsafe fn index(self) -> i32 { (self.base.value_ as isize).wrapping_shr(base_kShift_07636 as u32) as i32 }

    #[inline]
    pub unsafe fn register_code(self) -> i32 {
        (self.base.value_ as isize).wrapping_shr(base_kShift_07636 as u32) as i32
    }

    #[inline]
    pub unsafe fn GetRegister(self) -> Register {
        RegisterBase::<Register>::internal_from_code_i8_468cf(self.register_code() as i8)
    }

    #[inline]
    pub unsafe fn GetFloatRegister(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(self.register_code() as i8)
    }

    #[inline]
    pub unsafe fn GetDoubleRegister(self) -> XMMRegister {
        // On platforms where FloatRegister, DoubleRegister, and Simd128Register
        // are all the same type, it's convenient to treat everything as a
        // DoubleRegister, so be lax about type checking here.
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(self.register_code() as i8)
    }

    #[inline]
    pub unsafe fn GetSimd128Register(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(self.register_code() as i8)
    }

    /// On x64, Simd256 and Simd128 share the identical register.
    #[inline]
    pub unsafe fn GetSimd256RegisterAsSimd128(self) -> XMMRegister {
        RegisterBase::<XMMRegister>::internal_from_code_i8_46f6e(self.register_code() as i8)
    }

    #[inline]
    pub unsafe fn GetSimd256Register(self) -> YMMRegister { YMMRegister::from_code(self.register_code()) }

    #[inline]
    pub unsafe fn location_kind(self) -> LocationOperand_LocationKind {
        BitField_LocationKind_3_1_usize::base_decode_usize_aee8f::<
            { BitField_LocationKind_3_1_usize::base_kMask_80045 },
            { base_kShift_26d4c },
        >(self.base.value_)
    }

    #[inline]
    pub unsafe fn representation(self) -> MachineRepresentation {
        BitField_MachineRepresentation_4_8_usize::base_decode_usize_b90a7::<
            { BitField_MachineRepresentation_4_8_usize::base_kMask_1651f },
            { base_kShift_148a0 },
        >(self.base.value_)
    }

    #[inline]
    pub unsafe fn NumStackSlots(self) -> i32 { ElementSizeInPointers(self.representation()) }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_5f266(op: *mut InstructionOperand) -> *mut Self {
        op as *mut Self
    }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_def07(op: *const InstructionOperand) -> *const Self {
        op as *const Self
    }

    #[inline]
    pub unsafe fn cast_InstructionOperand_ref(op: *const InstructionOperand) -> Self { *(op as *const Self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocatedOperand {
    pub base: LocationOperand,
}

impl AllocatedOperand {
    #[inline]
    pub unsafe fn new(kind: LocationOperand_LocationKind, rep: MachineRepresentation, index: i32) -> Self {
        Self { base: LocationOperand::new(InstructionOperand::ALLOCATED, kind, rep, index) }
    }

    #[inline]
    pub unsafe fn New(
        zone: *mut Zone,
        kind: LocationOperand_LocationKind,
        rep: MachineRepresentation,
        index: i32,
    ) -> *mut Self {
        InstructionOperand::New_AllocatedOperand(zone, &Self::new(kind, rep, index))
    }

    #[inline]
    pub unsafe fn cast_InstructionOperand_ref(op: *const InstructionOperand) -> Self { *(op as *const Self) }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_fcd24(op: *const InstructionOperand) -> *const Self {
        op as *const Self
    }

    #[inline]
    pub unsafe fn compiler_cast_InstructionOperand_ptr_68857(op: *mut InstructionOperand) -> *mut Self {
        op as *mut Self
    }
}

impl InstructionOperand {
    #[inline]
    pub unsafe fn IsAnyLocationOperand(self) -> bool { self.kind() as i32 >= Self::FIRST_LOCATION_OPERAND_KIND as i32 }

    #[inline]
    pub unsafe fn IsLocationOperand(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && !IsFloatingPoint((*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation())
    }

    #[inline]
    pub unsafe fn IsFPLocationOperand(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && IsFloatingPoint((*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation())
    }

    #[inline]
    pub unsafe fn IsAnyRegister(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).location_kind()
                == LocationOperand::REGISTER
    }

    #[inline]
    pub unsafe fn IsRegister(this: *const Self) -> bool {
        Self::IsAnyRegister(this)
            && !IsFloatingPoint((*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation())
    }

    #[inline]
    pub unsafe fn IsFPRegister(this: *const Self) -> bool {
        Self::IsAnyRegister(this)
            && IsFloatingPoint((*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation())
    }

    #[inline]
    pub unsafe fn IsFloatRegister(this: *const Self) -> bool {
        Self::IsAnyRegister(this)
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kFloat32
    }

    #[inline]
    pub unsafe fn IsDoubleRegister(this: *const Self) -> bool {
        Self::IsAnyRegister(this)
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kFloat64
    }

    #[inline]
    pub unsafe fn IsSimd128Register(this: *const Self) -> bool {
        Self::IsAnyRegister(this)
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kSimd128
    }

    #[inline]
    pub unsafe fn CanBeSimd128Register(this: *const Self) -> bool {
        // IsSimd128Register is called for multiple purposes. Use this function when
        // we need to use a simd128 register only. On x64, Simd256 and Simd128 share
        // identical register code.
        if Self::IsAnyRegister(this) {
            let rep = (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation();
            return rep == machine_representation::kSimd128 || rep == machine_representation::kSimd256;
        }
        false
    }

    #[inline]
    pub unsafe fn IsSimd256Register(this: *const Self) -> bool {
        Self::IsAnyRegister(this)
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kSimd256
    }

    #[inline]
    pub unsafe fn IsAnyStackSlot(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).location_kind()
                == LocationOperand::STACK_SLOT
    }

    #[inline]
    pub unsafe fn IsStackSlot(this: *const Self) -> bool {
        Self::IsAnyStackSlot(this)
            && !IsFloatingPoint((*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation())
    }

    #[inline]
    pub unsafe fn IsFPStackSlot(this: *const Self) -> bool {
        Self::IsAnyStackSlot(this)
            && IsFloatingPoint((*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation())
    }

    #[inline]
    pub unsafe fn IsFloatStackSlot(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).location_kind()
                == LocationOperand::STACK_SLOT
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kFloat32
    }

    #[inline]
    pub unsafe fn IsDoubleStackSlot(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).location_kind()
                == LocationOperand::STACK_SLOT
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kFloat64
    }

    #[inline]
    pub unsafe fn IsSimd128StackSlot(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).location_kind()
                == LocationOperand::STACK_SLOT
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kSimd128
    }

    #[inline]
    pub unsafe fn IsSimd256StackSlot(this: *const Self) -> bool {
        (*this).IsAnyLocationOperand()
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).location_kind()
                == LocationOperand::STACK_SLOT
            && (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation()
                == machine_representation::kSimd256
    }

    #[inline]
    pub unsafe fn GetCanonicalizedValue(this: *const Self) -> usize {
        if (*this).IsAnyLocationOperand() {
            let mut canonical = machine_representation::kNone;
            if Self::IsFPRegister(this) {
                if kFPAliasing == aliasing_kind::kOverlap {
                    // We treat all FP register operands the same for simple aliasing.
                    canonical = machine_representation::kFloat64;
                } else if kFPAliasing == aliasing_kind::kIndependent {
                    if Self::IsSimd128Register(this) {
                        canonical = machine_representation::kSimd128;
                    } else {
                        canonical = machine_representation::kFloat64;
                    }
                } else {
                    // We need to distinguish FP register operands of different reps when
                    // aliasing is AliasingKind::kCombine (e.g. ARM).
                    canonical = (*LocationOperand::compiler_cast_InstructionOperand_ptr_def07(this)).representation();
                }
            }
            return BitField_u32_0_3_usize::base_update_usize_T_b269b::<
                { BitField_u32_0_3_usize::base_kMask_6fa5f },
                { base_kShift_185f4 },
            >(
                BitField_MachineRepresentation_4_8_usize::base_update_usize_T_baa15::<
                    { BitField_MachineRepresentation_4_8_usize::base_kMask_1651f },
                    { base_kShift_148a0 },
                >((*this).value_, canonical),
                Self::ALLOCATED,
            );
        }
        (*this).value_
    }

    #[inline]
    pub unsafe fn HasComplexAliasing(this: *const Self) -> bool {
        (kFPAliasing == aliasing_kind::kCombine && Self::IsFPRegister(this))
            || (Self::IsAnyStackSlot(this) && LocationOperand::cast_InstructionOperand_ref(this).NumStackSlots() > 1)
    }

    #[inline]
    pub unsafe fn InterferesWith(this: *const Self, other: *const Self) -> bool {
        if !Self::HasComplexAliasing(this) && !Self::HasComplexAliasing(other) {
            return Self::EqualsCanonicalized(this, other);
        }
        Self::InterferesWithSlow(this, other)
    }
}

/// Returns whether a general-purpose {LocationOperand} (register or stack slot)
/// has a 32-bit representation. Note that {ElementSizeInBytes} cannot be used
/// here because under pointer compression {kTagged*} and {kProtectedPointer}
/// have 4-byte on-heap size but occupy full 64-bit registers and stack slots on
/// 64-bit targets.
#[inline]
pub unsafe fn Is32BitOperand_InstructionOperand_ref(operand: *const InstructionOperand) -> bool {
    let rep = LocationOperand::cast_InstructionOperand_ref(operand).representation();
    rep == machine_representation::kWord32 || IsAnyCompressed(rep)
}

#[inline]
pub unsafe fn Is32BitOperand(operand: *const InstructionOperand) -> bool {
    Is32BitOperand_InstructionOperand_ref(operand)
}

/// Required for maps that don't care about machine type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperandModuloType {
    pub _empty: u8,
}

impl CompareOperandModuloType {
    #[inline]
    pub unsafe fn call(self, a: *const InstructionOperand, b: *const InstructionOperand) -> bool {
        InstructionOperand::CompareCanonicalized(a, b)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOperands {
    pub source_: InstructionOperand,
    pub destination_: InstructionOperand,
}

impl MoveOperands {
    #[inline]
    pub unsafe fn new(source: InstructionOperand, destination: InstructionOperand) -> Self {
        Self { source_: source, destination_: destination }
    }

    #[inline]
    pub unsafe fn source_const(this: *const Self) -> *const InstructionOperand { &raw const (*this).source_ }

    #[inline]
    pub unsafe fn source(this: *mut Self) -> *mut InstructionOperand { &raw mut (*this).source_ }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, operand: InstructionOperand) { (*this).source_ = operand; }

    #[inline]
    pub unsafe fn destination_const(this: *const Self) -> *const InstructionOperand { &raw const (*this).destination_ }

    #[inline]
    pub unsafe fn destination(this: *mut Self) -> *mut InstructionOperand { &raw mut (*this).destination_ }

    #[inline]
    pub unsafe fn set_destination(this: *mut Self, operand: InstructionOperand) { (*this).destination_ = operand; }

    /// The gap resolver marks moves as "in-progress" by clearing the
    /// destination (but not the source).
    #[inline]
    pub unsafe fn IsPending(this: *const Self) -> bool {
        (*this).destination_.IsInvalid() && !(*this).source_.IsInvalid()
    }

    #[inline]
    pub unsafe fn SetPending(this: *mut Self) { (*this).destination_ = InstructionOperand::new(); }

    /// A move is redundant if it's been eliminated or if its source and
    /// destination are the same.
    #[inline]
    pub unsafe fn IsRedundant(this: *const Self) -> bool {
        Self::IsEliminated(this)
            || InstructionOperand::EqualsCanonicalized(&raw const (*this).source_, &raw const (*this).destination_)
    }

    /// We clear both operands to indicate move that's been eliminated.
    #[inline]
    pub unsafe fn Eliminate(this: *mut Self) {
        (*this).destination_ = InstructionOperand::new();
        (*this).source_ = (*this).destination_;
    }

    #[inline]
    pub unsafe fn IsEliminated(this: *const Self) -> bool { (*this).source_.IsInvalid() }

    #[inline]
    pub unsafe fn Equals(this: *const Self, that: *const Self) -> bool {
        if Self::IsRedundant(this) && Self::IsRedundant(that) {
            return true;
        }
        InstructionOperand::Equals(&raw const (*this).source_, &raw const (*that).source_)
            && InstructionOperand::Equals(&raw const (*this).destination_, &raw const (*that).destination_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParallelMove {
    pub base: ZoneVector<*mut MoveOperands>,
}

impl ParallelMove {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self { Self { base: ZoneVector::<*mut MoveOperands>::new(zone) } }

    #[inline]
    pub unsafe fn AddMove(
        this: *mut Self,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
    ) -> *mut MoveOperands {
        Self::AddMove_Zone_ptr(
            this,
            from,
            to,
            ZoneVector::<*mut MoveOperands>::zone(this as *const ZoneVector<*mut MoveOperands>),
        )
    }

    #[inline]
    pub unsafe fn AddMove_Zone_ptr(
        this: *mut Self,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
        operand_allocation_zone: *mut Zone,
    ) -> *mut MoveOperands {
        if InstructionOperand::EqualsCanonicalized(from, to) {
            return std::ptr::null_mut::<MoveOperands>();
        }
        let move_ =
            Zone::internal_New_T_102_41a51::<MoveOperands>(operand_allocation_zone, MoveOperands::new(*from, *to));
        if ZoneVector::<*mut MoveOperands>::empty(this as *const ZoneVector<*mut MoveOperands>) {
            ZoneVector::<*mut MoveOperands>::internal_reserve_usize_5e1d3(
                this as *mut ZoneVector<*mut MoveOperands>,
                4,
            );
        }
        ZoneVector::<*mut MoveOperands>::internal_push_back_T_8c5cf(
            this as *mut ZoneVector<*mut MoveOperands>,
            &raw const move_,
        );
        move_
    }
}

/// TODOC(dmercadier): what is a ReferenceMap exactly, what does it contain,
/// when is it created, and what is it used for?
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReferenceMap {
    pub reference_operands_: ZoneVector<InstructionOperand>,
    pub instruction_position_: i32,
}

impl ReferenceMap {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { reference_operands_: ZoneVector::<InstructionOperand>::new(zone), instruction_position_: -1 }
    }

    #[inline]
    pub unsafe fn reference_operands(this: *const Self) -> *const ZoneVector<InstructionOperand> {
        &raw const (*this).reference_operands_
    }

    #[inline]
    pub unsafe fn instruction_position(this: *const Self) -> i32 { (*this).instruction_position_ }

    #[inline]
    pub unsafe fn set_instruction_position(this: *mut Self, pos: i32) { (*this).instruction_position_ = pos; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Instruction {
    pub opcode_: u32,
    pub bit_field_: u32,
    pub parallel_moves_: [*mut ParallelMove; 2],
    pub reference_map_: *mut ReferenceMap,
    pub block_: *mut InstructionBlock,
    pub operands_: [InstructionOperand; 1],
}

impl Instruction {
    #[inline]
    pub unsafe fn OutputCount(this: *const Self) -> usize {
        BitField_usize_0_8::base_decode_u32_04ef3::<{ BitField_usize_0_8::base_kMask_3819d }, { base_kShift_185f4 }>(
            (*this).bit_field_,
        )
    }

    #[inline]
    pub unsafe fn OutputAt_const(this: *const Self, i: usize) -> *const InstructionOperand {
        (&raw const (*this).operands_ as *const InstructionOperand).add(i)
    }

    #[inline]
    pub unsafe fn OutputAt(this: *mut Self, i: usize) -> *mut InstructionOperand {
        (&raw mut (*this).operands_ as *mut InstructionOperand).add(i)
    }

    #[inline]
    pub unsafe fn HasOutput(this: *const Self) -> bool { Self::OutputCount(this) > 0 }

    #[inline]
    pub unsafe fn Output_const(this: *const Self) -> *const InstructionOperand { Self::OutputAt_const(this, 0) }

    #[inline]
    pub unsafe fn Output(this: *mut Self) -> *mut InstructionOperand { Self::OutputAt(this, 0) }

    #[inline]
    pub unsafe fn InputCount(this: *const Self) -> usize {
        BitField_usize_8_16::base_decode_u32_04ef3::<{ BitField_usize_8_16::base_kMask_5d018 }, { base_kShift_20d63 }>(
            (*this).bit_field_,
        )
    }

    #[inline]
    pub unsafe fn InputAt_const(this: *const Self, i: usize) -> *const InstructionOperand {
        (&raw const (*this).operands_ as *const InstructionOperand).add(Self::OutputCount(this).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn InputAt(this: *mut Self, i: usize) -> *mut InstructionOperand {
        (&raw mut (*this).operands_ as *mut InstructionOperand).add(Self::OutputCount(this).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn TempCount(this: *const Self) -> usize {
        BitField_usize_24_6::base_decode_u32_04ef3::<{ BitField_usize_24_6::base_kMask_380fc }, { base_kShift_caed2 }>(
            (*this).bit_field_,
        )
    }

    #[inline]
    pub unsafe fn TempAt_const(this: *const Self, i: usize) -> *const InstructionOperand {
        (&raw const (*this).operands_ as *const InstructionOperand)
            .add(Self::OutputCount(this).wrapping_add(Self::InputCount(this)).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn TempAt(this: *mut Self, i: usize) -> *mut InstructionOperand {
        (&raw mut (*this).operands_ as *mut InstructionOperand)
            .add(Self::OutputCount(this).wrapping_add(Self::InputCount(this)).wrapping_add(i))
    }

    #[inline]
    pub unsafe fn opcode(this: *const Self) -> u32 { (*this).opcode_ }

    #[inline]
    pub unsafe fn arch_opcode(this: *const Self) -> ArchOpcode {
        ArchOpcodeField::base_decode_u32_f0a0f::<{ ArchOpcodeField::base_kMask_abd1f }, { base_kShift_185f4 }>(
            Self::opcode(this),
        )
    }

    #[inline]
    pub unsafe fn addressing_mode(this: *const Self) -> AddressingMode {
        AddressingModeField::base_decode_u32_b9b77::<{ AddressingModeField::base_kMask_b8a30 }, { base_kShift_f0bc7 }>(
            Self::opcode(this),
        )
    }

    #[inline]
    pub unsafe fn flags_mode(this: *const Self) -> FlagsMode {
        FlagsModeField::base_decode_u32_f0a0f::<{ FlagsModeField::base_kMask_4535f }, { base_kShift_c9e3a }>(
            Self::opcode(this),
        )
    }

    #[inline]
    pub unsafe fn flags_condition(this: *const Self) -> FlagsCondition {
        FlagsConditionField::base_decode_u32_b9b77::<{ FlagsConditionField::base_kMask_365af }, { base_kShift_28f21 }>(
            Self::opcode(this),
        )
    }

    #[inline]
    pub unsafe fn shared_base(this: *const Self) -> StrongAlias<SharedFlagTag, bool> {
        BitField_SharedFlag_29_1::base_decode_u32_e93b5::<{ BitField_SharedFlag_29_1::base_kMask_315b9 }>(Self::opcode(
            this,
        ))
    }

    #[inline]
    pub unsafe fn misc(this: *const Self) -> i32 {
        BitField_i32_23_9::base_decode_u32_94e85::<{ BitField_i32_23_9::base_kMask_b3035 }, { base_kShift_ac8b2 }>(
            Self::opcode(this),
        )
    }

    #[inline]
    pub unsafe fn HasMemoryAccessMode(this: *const Self) -> bool { HasMemoryAccessMode(Self::arch_opcode(this)) }

    #[inline]
    pub unsafe fn memory_access_mode(this: *const Self) -> MemoryAccessMode {
        AccessModeField::base_decode_u32_f0a0f::<{ AccessModeField::base_kMask_78aeb }, { base_kShift_c1c55 }>(
            Self::opcode(this),
        )
    }

    #[inline]
    pub unsafe fn New(zone: *mut Zone, opcode: u32) -> *mut Self {
        Self::New_usize(
            zone,
            opcode,
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
            0,
            std::ptr::null_mut::<InstructionOperand>(),
        )
    }

    #[inline]
    pub unsafe fn New_usize(
        zone: *mut Zone,
        opcode: u32,
        output_count: usize,
        outputs: *mut InstructionOperand,
        input_count: usize,
        inputs: *mut InstructionOperand,
        temp_count: usize,
        temps: *mut InstructionOperand,
    ) -> *mut Self {
        // TODO(turbofan): Handle this gracefully. See crbug.com/582702.
        rt::check!(
            BitField_usize_8_16::base_is_valid_usize_6a083::<{ BitField_usize_8_16::base_kMax_ea57f }>(input_count),
            V8_Fatal,
            c"InputCountField::is_valid(input_count)"
        );
        let mut total_extra_ops = output_count.wrapping_add(input_count).wrapping_add(temp_count);
        if total_extra_ops != 0 {
            total_extra_ops = total_extra_ops.wrapping_sub(1);
        }
        let size = RoundUp_usize(size_of::<Self>(), size_of::<InstructionOperand>() as isize)
            .wrapping_add(total_extra_ops.wrapping_mul(size_of::<InstructionOperand>())) as i32;
        let p_1 = Zone::Allocate(zone, size as usize) as *mut Self;
        Self::ctor_usize(p_1, opcode, output_count, outputs, input_count, inputs, temp_count, temps);
        p_1
    }

    #[inline]
    pub unsafe fn MarkAsCall(this: *mut Self) -> *mut Self {
        (*this).bit_field_ = BitField_bool_30_1::update_u32_bool::<
            { BitField_bool_30_1::base_kMask_4f662 },
            { base_kShift_ef6c2 },
        >((*this).bit_field_, true);
        this
    }

    #[inline]
    pub unsafe fn IsCall(this: *const Self) -> bool {
        BitField_bool_30_1::base_decode_u32_37bc9::<{ BitField_bool_30_1::base_kMask_4f662 }>((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn NeedsReferenceMap(this: *const Self) -> bool { Self::IsCall(this) }

    #[inline]
    pub unsafe fn HasReferenceMap(this: *const Self) -> bool { !(*this).reference_map_.is_null() }

    #[inline]
    pub unsafe fn ClobbersRegisters(this: *const Self) -> bool { Self::IsCall(this) }

    #[inline]
    pub unsafe fn ClobbersTemps(this: *const Self) -> bool { Self::IsCall(this) }

    #[inline]
    pub unsafe fn ClobbersDoubleRegisters(this: *const Self) -> bool { Self::IsCall(this) }

    #[inline]
    pub unsafe fn reference_map(this: *const Self) -> *mut ReferenceMap { (*this).reference_map_ }

    #[inline]
    pub unsafe fn set_reference_map(this: *mut Self, map: *mut ReferenceMap) { (*this).reference_map_ = map; }

    #[inline]
    pub unsafe fn OverwriteWithNop(this: *mut Self) {
        (*this).opcode_ = ArchOpcodeField::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(kArchNop);
        (*this).bit_field_ = 0;
        (*this).reference_map_ = std::ptr::null_mut::<ReferenceMap>();
    }

    #[inline]
    pub unsafe fn IsNop(this: *const Self) -> bool { Self::arch_opcode(this) == kArchNop }

    #[inline]
    pub unsafe fn IsDeoptimizeCall(this: *const Self) -> bool {
        Self::arch_opcode(this) == kArchDeoptimize
            || FlagsModeField::base_decode_u32_f0a0f::<{ FlagsModeField::base_kMask_4535f }, { base_kShift_c9e3a }>(
                Self::opcode(this),
            ) == kFlags_deoptimize
    }

    #[inline]
    pub unsafe fn IsTrap(this: *const Self) -> bool {
        FlagsModeField::base_decode_u32_f0a0f::<{ FlagsModeField::base_kMask_4535f }, { base_kShift_c9e3a }>(
            Self::opcode(this),
        ) == kFlags_trap
    }

    #[inline]
    pub unsafe fn IsConditionalTrap(this: *const Self) -> bool {
        FlagsModeField::base_decode_u32_f0a0f::<{ FlagsModeField::base_kMask_4535f }, { base_kShift_c9e3a }>(
            Self::opcode(this),
        ) == kFlags_conditional_trap
    }

    #[inline]
    pub unsafe fn IsJump(this: *const Self) -> bool { Self::arch_opcode(this) == kArchJmp }

    #[inline]
    pub unsafe fn IsRet(this: *const Self) -> bool { Self::arch_opcode(this) == kArchRet }

    #[inline]
    pub unsafe fn IsTailCall(this: *const Self) -> bool {
        Self::arch_opcode(this) as i32 <= kArchTailCallWasmIndirect as i32
    }

    #[inline]
    pub unsafe fn HasCallDescriptorFlag(this: *const Self, flag: CallDescriptor_Flag) -> bool {
        (BitField_i32_23_9::base_decode_u32_94e85::<{ BitField_i32_23_9::base_kMask_b3035 }, { base_kShift_ac8b2 }>(
            Self::opcode(this),
        ) & flag as i32)
            != 0
    }

    #[inline]
    pub unsafe fn WasmSignatureHashInputIndex(this: *const Self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        match Self::arch_opcode(this) {
            kArchCallWasmFunctionIndirect => Self::InputCount(this)
                .wrapping_sub(1)
                .wrapping_sub(Self::HasCallDescriptorFlag(this, CallDescriptor::kHasExceptionHandler) as usize)
                .wrapping_sub(
                    3i32.wrapping_mul(Self::HasCallDescriptorFlag(this, CallDescriptor::kHasEffectHandler) as i32)
                        as usize,
                ),
            kArchTailCallWasmIndirect => Self::InputCount(this).wrapping_sub(3),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// For call instructions, computes the index of the CodeEntrypointTag input.
    #[inline]
    pub unsafe fn CodeEnrypointTagInputIndex(this: *const Self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        match Self::arch_opcode(this) {
            kArchCallCodeObject => Self::InputCount(this)
                .wrapping_sub(1)
                .wrapping_sub(Self::HasCallDescriptorFlag(this, CallDescriptor::kHasExceptionHandler) as usize)
                .wrapping_sub(
                    3i32.wrapping_mul(Self::HasCallDescriptorFlag(this, CallDescriptor::kHasEffectHandler) as i32)
                        as usize,
                ),
            kArchTailCallCodeObject => Self::InputCount(this).wrapping_sub(3),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    /// For JS call instructions, computes the index of the expected parameter
    /// count input.
    #[inline]
    pub unsafe fn JSCallExpectedParameterCountInputIndex(this: *const Self) -> usize {
        // Keep in sync with instruction-selector.cc where the inputs are assembled.
        Self::InputCount(this)
            .wrapping_sub(1)
            .wrapping_sub(Self::HasCallDescriptorFlag(this, CallDescriptor::kHasExceptionHandler) as usize)
            .wrapping_sub(
                3i32.wrapping_mul(Self::HasCallDescriptorFlag(this, CallDescriptor::kHasEffectHandler) as i32) as usize,
            )
    }
}

pub type Instruction_GapPosition = u32;
impl Instruction {
    pub const START: Instruction_GapPosition = 0;
    pub const END: Instruction_GapPosition = 1;
    pub const FIRST_GAP_POSITION: Instruction_GapPosition = Self::START;
    pub const LAST_GAP_POSITION: Instruction_GapPosition = Self::END;

    #[inline]
    pub unsafe fn GetOrCreateParallelMove(
        this: *mut Self,
        pos: Instruction_GapPosition,
        zone: *mut Zone,
    ) -> *mut ParallelMove {
        if (*(&raw mut (*this).parallel_moves_ as *mut *mut ParallelMove).offset(pos as isize)).is_null() {
            *(&raw mut (*this).parallel_moves_ as *mut *mut ParallelMove).offset(pos as isize) =
                Zone::internal_New_T_102_41a51::<ParallelMove>(zone, ParallelMove::new(zone));
        }
        *(&raw mut (*this).parallel_moves_ as *mut *mut ParallelMove).offset(pos as isize)
    }

    #[inline]
    pub unsafe fn GetParallelMove(this: *mut Self, pos: Instruction_GapPosition) -> *mut ParallelMove {
        *(&raw mut (*this).parallel_moves_ as *mut *mut ParallelMove).offset(pos as isize)
    }

    #[inline]
    pub unsafe fn GetParallelMove_const(this: *const Self, pos: Instruction_GapPosition) -> *const ParallelMove {
        *(&raw const (*this).parallel_moves_ as *const *mut ParallelMove).offset(pos as isize)
    }

    #[inline]
    pub unsafe fn parallel_moves_const(this: *const Self) -> *const *mut ParallelMove {
        &raw const (*this).parallel_moves_[0]
    }

    #[inline]
    pub unsafe fn parallel_moves(this: *mut Self) -> *mut *mut ParallelMove { &raw mut (*this).parallel_moves_[0] }

    /// The block_id may be invalidated in JumpThreading. It is only important for
    /// register allocation, to avoid searching for blocks from instruction
    /// indexes.
    #[inline]
    pub unsafe fn block(this: *const Self) -> *mut InstructionBlock { (*this).block_ }

    #[inline]
    pub unsafe fn set_block(this: *mut Self, block: *mut InstructionBlock) { (*this).block_ = block; }

    pub const kMaxOutputCount: usize = BitField_usize_0_8::base_kMax_446dd as usize;

    pub const kMaxInputCount: usize = BitField_usize_8_16::base_kMax_ea57f as usize;

    pub const kMaxTempCount: usize = BitField_usize_24_6::base_kMax_b4041 as usize;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RpoNumber {
    pub index_: i32,
}

impl RpoNumber {
    pub const kInvalidRpoNumber: i32 = -1;

    #[inline]
    pub unsafe fn new() -> Self { Self { index_: Self::kInvalidRpoNumber } }

    #[inline]
    pub unsafe fn ToInt(self) -> i32 { self.index_ }

    #[inline]
    pub unsafe fn ToSize(self) -> usize { self.index_ as usize }

    #[inline]
    pub unsafe fn IsValid(self) -> bool { self.index_ >= 0 }

    #[inline]
    pub unsafe fn FromInt(index: i32) -> Self { Self::new_i32(index) }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new_i32(Self::kInvalidRpoNumber) }

    #[inline]
    pub unsafe fn IsNext(self, other: Self) -> bool { other.index_ == self.index_.wrapping_add(1) }

    #[inline]
    pub unsafe fn Next(self) -> Self { Self::new_i32(self.index_.wrapping_add(1)) }

    /// Comparison operators.
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.index_ == other.index_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.index_ != other.index_ }

    #[inline]
    pub unsafe fn op_gt(self, other: Self) -> bool { self.index_ > other.index_ }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.index_ < other.index_ }

    #[inline]
    pub unsafe fn op_le(self, other: Self) -> bool { self.index_ <= other.index_ }

    #[inline]
    pub unsafe fn op_ge(self, other: Self) -> bool { self.index_ >= other.index_ }

    #[inline]
    pub unsafe fn new_i32(index: i32) -> Self { Self { index_: index } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Constant {
    pub type_: Constant_Type,
    pub rmode_: RelocInfo_Mode,
    pub value_: isize,
}

pub type Constant_Type = u32;
impl Constant {
    pub const kInt32: Constant_Type = 0;
    pub const kInt64: Constant_Type = 1;
    pub const kFloat32: Constant_Type = 2;
    pub const kFloat64: Constant_Type = 3;
    pub const kExternalReference: Constant_Type = 4;
    pub const kCompressedHeapObject: Constant_Type = 5;
    pub const kHeapObject: Constant_Type = 6;
    pub const kRpoNumber: Constant_Type = 7;

    #[inline]
    pub unsafe fn new_isize(v: isize) -> Self { Self { type_: Self::kInt64, rmode_: RelocInfo::NO_INFO, value_: v } }

    #[inline]
    pub unsafe fn new(v: f32) -> Self {
        Self {
            type_: Self::kFloat32,
            rmode_: RelocInfo::NO_INFO,
            value_: base_bit_cast_T_144_2b5b3::<f32, i32>(&raw const v) as isize,
        }
    }

    #[inline]
    pub unsafe fn new_Float32(v: Float32) -> Self {
        Self { type_: Self::kFloat32, rmode_: RelocInfo::NO_INFO, value_: v.get_bits() as isize }
    }

    #[inline]
    pub unsafe fn new_f64(v: f64) -> Self {
        Self {
            type_: Self::kFloat64,
            rmode_: RelocInfo::NO_INFO,
            value_: base_bit_cast_T_144_2b5b3::<f64, isize>(&raw const v),
        }
    }

    #[inline]
    pub unsafe fn new_Float64(v: Float64) -> Self {
        Self { type_: Self::kFloat64, rmode_: RelocInfo::NO_INFO, value_: v.get_bits() as isize }
    }

    #[inline]
    pub unsafe fn new_ExternalReference(ref_: ExternalReference) -> Self {
        Self {
            type_: Self::kExternalReference,
            rmode_: RelocInfo::NO_INFO,
            value_: base_bit_cast_T_144_2b5b3::<usize, isize>(&ref_.raw()),
        }
    }

    #[inline]
    pub unsafe fn new_Handle_HeapObject(obj: Handle<HeapObject>, is_compressed: bool) -> Self {
        Self {
            type_: if is_compressed { Self::kCompressedHeapObject } else { Self::kHeapObject },
            rmode_: RelocInfo::NO_INFO,
            value_: base_bit_cast_T_144_2b5b3::<Handle<HeapObject>, isize>(&raw const obj),
        }
    }

    #[inline]
    pub unsafe fn new_RpoNumber(rpo: RpoNumber) -> Self {
        Self { type_: Self::kRpoNumber, rmode_: RelocInfo::NO_INFO, value_: rpo.ToInt() as isize }
    }

    #[inline]
    pub unsafe fn type_(self) -> Constant_Type { self.type_ }

    #[inline]
    pub unsafe fn rmode(self) -> RelocInfo_Mode { self.rmode_ }

    #[inline]
    pub unsafe fn FitsInInt32(self) -> bool {
        if self.type_() == Self::kInt32 {
            return true;
        }
        self.value_ >= i32::MIN as isize && self.value_ <= i32::MAX as isize
    }

    #[inline]
    pub unsafe fn ToInt32(self) -> i32 {
        let value = self.value_ as i32;
        value
    }

    #[inline]
    pub unsafe fn ToInt64(self) -> isize {
        if self.type_() == Self::kInt32 {
            return self.ToInt32() as isize;
        }
        self.value_
    }

    #[inline]
    pub unsafe fn ToFloat32(self) -> f32 {
        // TODO(ahaas): We should remove this function. If value_ has the bit
        // representation of a signalling NaN, then returning it as float can cause
        // the signalling bit to flip, and value_ is returned as a quiet NaN.
        base_bit_cast_T_144_2b5b3::<i32, f32>(&(self.value_ as i32))
    }

    /// TODO(ahaas): All callers of ToFloat32() should call this function instead
    /// to preserve signaling NaNs.
    #[inline]
    pub unsafe fn ToFloat32Safe(self) -> Float32 { Float32::FromBits(self.value_ as u32) }

    #[inline]
    pub unsafe fn ToFloat64(this: *const Self) -> Double {
        Double::new_usize(base_bit_cast_T_144_2b5b3::<isize, usize>(&raw const (*this).value_))
    }

    #[inline]
    pub unsafe fn ToExternalReference(self) -> ExternalReference {
        ExternalReference::FromRawAddress(self.value_ as usize)
    }

    #[inline]
    pub unsafe fn ToRpoNumber(self) -> RpoNumber { RpoNumber::FromInt(self.value_ as i32) }
}

pub type StateValueKind = u8;
pub mod state_value_kind {
    pub const kArgumentsElements: u8 = 0;
    pub const kArgumentsLength: u8 = 1;
    pub const kRestLength: u8 = 2;
    pub const kPlain: u8 = 3;
    pub const kOptimizedOut: u8 = 4;
    pub const kNestedObject: u8 = 5;
    pub const kDuplicate: u8 = 6;
    pub const kStringConcat: u8 = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueDescriptor {
    pub kind_: StateValueKind,
    pub type_: MachineType,
    pub id_: usize,
}

impl StateValueDescriptor {
    #[inline(always)]
    pub unsafe fn args_type_(&self) -> *mut CreateArgumentsType {
        (&raw const *self as *mut u8).add(8) as *mut CreateArgumentsType
    }
}

impl StateValueDescriptor {
    #[inline]
    pub unsafe fn ArgumentsElements(type_: CreateArgumentsType) -> Self {
        let mut descr = Self::new(state_value_kind::kArgumentsElements, MachineType::AnyTagged());
        *descr.args_type_() = type_;
        descr
    }

    #[inline]
    pub unsafe fn ArgumentsLength() -> Self { Self::new(state_value_kind::kArgumentsLength, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn RestLength() -> Self { Self::new(state_value_kind::kRestLength, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn Plain(type_: MachineType) -> Self { Self::new(state_value_kind::kPlain, type_) }

    #[inline]
    pub unsafe fn OptimizedOut() -> Self { Self::new(state_value_kind::kOptimizedOut, MachineType::AnyTagged()) }

    #[inline]
    pub unsafe fn Recursive(id: usize) -> Self {
        let mut descr = Self::new(state_value_kind::kNestedObject, MachineType::AnyTagged());
        descr.id_ = id;
        descr
    }

    #[inline]
    pub unsafe fn Duplicate(id: usize) -> Self {
        let mut descr = Self::new(state_value_kind::kDuplicate, MachineType::AnyTagged());
        descr.id_ = id;
        descr
    }

    #[inline]
    pub unsafe fn StringConcat(id: usize) -> Self {
        let mut descr = Self::new(state_value_kind::kStringConcat, MachineType::AnyTagged());
        descr.id_ = id;
        descr
    }

    #[inline]
    pub unsafe fn IsArgumentsElements(self) -> bool { self.kind_ == state_value_kind::kArgumentsElements }

    #[inline]
    pub unsafe fn IsArgumentsLength(self) -> bool { self.kind_ == state_value_kind::kArgumentsLength }

    #[inline]
    pub unsafe fn IsRestLength(self) -> bool { self.kind_ == state_value_kind::kRestLength }

    #[inline]
    pub unsafe fn IsPlain(self) -> bool { self.kind_ == state_value_kind::kPlain }

    #[inline]
    pub unsafe fn IsNestedObject(self) -> bool { self.kind_ == state_value_kind::kNestedObject }

    #[inline]
    pub unsafe fn IsNested(self) -> bool {
        self.kind_ == state_value_kind::kNestedObject || self.kind_ == state_value_kind::kStringConcat
    }

    #[inline]
    pub unsafe fn IsDuplicate(self) -> bool { self.kind_ == state_value_kind::kDuplicate }

    #[inline]
    pub unsafe fn IsStringConcat(self) -> bool { self.kind_ == state_value_kind::kStringConcat }

    #[inline]
    pub unsafe fn type_(self) -> MachineType { self.type_ }

    #[inline]
    pub unsafe fn id(self) -> usize { self.id_ }

    #[inline]
    pub unsafe fn arguments_type(mut self) -> CreateArgumentsType { *self.args_type_() }

    #[inline]
    pub unsafe fn new(kind: StateValueKind, type_: MachineType) -> Self { Self { kind_: kind, type_, id_: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueList {
    pub fields_: ZoneVector<StateValueDescriptor>,
    pub nested_: ZoneVector<*mut StateValueList>,
}

impl StateValueList {
    #[inline]
    pub unsafe fn new(zone: *mut Zone) -> Self {
        Self { fields_: ZoneVector::<StateValueDescriptor>::new(zone), nested_: ZoneVector::<*mut Self>::new(zone) }
    }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize {
        ZoneVector::<StateValueDescriptor>::size(&raw const (*this).fields_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueList_Value {
    pub desc: *mut StateValueDescriptor,
    pub nested: *mut StateValueList,
}

impl StateValueList_Value {
    #[inline]
    pub unsafe fn new(desc: *mut StateValueDescriptor, nested: *mut StateValueList) -> Self { Self { desc, nested } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueList_iterator {
    pub field_iterator: *mut StateValueDescriptor,
    pub nested_iterator: *mut *mut StateValueList,
}

impl StateValueList_iterator {
    /// Bare minimum of operators needed for range iteration.
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.field_iterator != other.field_iterator }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if (*(*this).field_iterator).IsNested() {
            (*this).nested_iterator = (*this).nested_iterator.add(1);
        }
        (*this).field_iterator = (*this).field_iterator.add(1);
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> StateValueList_Value {
        let desc = (*this).field_iterator;
        let nested: *mut StateValueList =
            if (*desc).IsNested() { *(*this).nested_iterator } else { std::ptr::null_mut::<StateValueList>() };
        StateValueList_Value::new(desc, nested)
    }

    #[inline]
    pub unsafe fn new(it: *mut StateValueDescriptor, nested: *mut *mut StateValueList) -> Self {
        Self { field_iterator: it, nested_iterator: nested }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateValueList_Slice {
    pub start_position: *mut StateValueDescriptor,
    pub fields_count: usize,
}

impl StateValueList {
    #[inline]
    pub unsafe fn ReserveSize(this: *mut Self, size: usize) {
        ZoneVector::<StateValueDescriptor>::internal_reserve_usize_5e1d3(&raw mut (*this).fields_, size);
    }

    #[inline]
    pub unsafe fn PushRecursiveField(this: *mut Self, zone: *mut Zone, id: usize) -> *mut Self {
        ZoneVector::<StateValueDescriptor>::internal_push_back_T_ed28d(
            &raw mut (*this).fields_,
            &mut StateValueDescriptor::Recursive(id),
        );
        let nested = Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(zone));
        ZoneVector::<*mut Self>::internal_push_back_T_8c5cf(&raw mut (*this).nested_, &raw const nested);
        nested
    }

    #[inline]
    pub unsafe fn PushStringConcat(this: *mut Self, zone: *mut Zone, id: usize) -> *mut Self {
        ZoneVector::<StateValueDescriptor>::internal_push_back_T_ed28d(
            &raw mut (*this).fields_,
            &mut StateValueDescriptor::StringConcat(id),
        );
        let nested = Zone::internal_New_T_102_41a51::<Self>(zone, Self::new(zone));
        ZoneVector::<*mut Self>::internal_push_back_T_8c5cf(&raw mut (*this).nested_, &raw const nested);
        nested
    }

    #[inline]
    pub unsafe fn PushArgumentsElements(this: *mut Self, type_: CreateArgumentsType) {
        ZoneVector::<StateValueDescriptor>::internal_push_back_T_ed28d(
            &raw mut (*this).fields_,
            &mut StateValueDescriptor::ArgumentsElements(type_),
        );
    }

    #[inline]
    pub unsafe fn PushArgumentsLength(this: *mut Self) {
        ZoneVector::<StateValueDescriptor>::internal_push_back_T_ed28d(
            &raw mut (*this).fields_,
            &mut StateValueDescriptor::ArgumentsLength(),
        );
    }

    #[inline]
    pub unsafe fn PushRestLength(this: *mut Self) {
        ZoneVector::<StateValueDescriptor>::internal_push_back_T_ed28d(
            &raw mut (*this).fields_,
            &mut StateValueDescriptor::RestLength(),
        );
    }

    #[inline]
    pub unsafe fn PushDuplicate(this: *mut Self, id: usize) {
        ZoneVector::<StateValueDescriptor>::internal_push_back_T_ed28d(
            &raw mut (*this).fields_,
            &mut StateValueDescriptor::Duplicate(id),
        );
    }

    #[inline]
    pub unsafe fn PushPlain(this: *mut Self, type_: MachineType) {
        ZoneVector::<StateValueDescriptor>::internal_push_back_T_ed28d(
            &raw mut (*this).fields_,
            &mut StateValueDescriptor::Plain(type_),
        );
    }

    #[inline]
    pub unsafe fn PushOptimizedOut(this: *mut Self, num: usize) {
        ZoneVector::<StateValueDescriptor>::insert(
            &raw mut (*this).fields_,
            ZoneVector::<StateValueDescriptor>::end(&raw mut (*this).fields_),
            num,
            &StateValueDescriptor::OptimizedOut(),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> StateValueList_iterator {
        StateValueList_iterator::new(
            ZoneVector::<StateValueDescriptor>::begin(&raw mut (*this).fields_),
            ZoneVector::<*mut Self>::begin(&raw mut (*this).nested_),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> StateValueList_iterator {
        StateValueList_iterator::new(
            ZoneVector::<StateValueDescriptor>::end(&raw mut (*this).fields_),
            ZoneVector::<*mut Self>::end(&raw mut (*this).nested_),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FrameStateDescriptor {
    pub type_: FrameStateType,
    pub bailout_id_: BytecodeOffset,
    pub frame_state_combine_: OutputFrameStateCombine,
    pub parameters_count_: u16,
    pub max_arguments_: u16,
    pub locals_count_: usize,
    pub stack_count_: usize,
    pub total_conservative_frame_size_in_bytes_: usize,
    pub values_: StateValueList,
    pub shared_info_: MaybeHandle<SharedFunctionInfo>,
    pub bytecode_array_: MaybeHandle<BytecodeArray>,
    pub outer_state_: *mut FrameStateDescriptor,
    pub wasm_function_index_: u32,
}

impl FrameStateDescriptor {
    #[inline]
    pub unsafe fn type_(this: *const Self) -> FrameStateType { (*this).type_ }

    #[inline]
    pub unsafe fn bailout_id(this: *const Self) -> BytecodeOffset { (*this).bailout_id_ }

    #[inline]
    pub unsafe fn state_combine(this: *const Self) -> OutputFrameStateCombine { (*this).frame_state_combine_ }

    #[inline]
    pub unsafe fn parameters_count(this: *const Self) -> u16 { (*this).parameters_count_ }

    #[inline]
    pub unsafe fn max_arguments(this: *const Self) -> u16 { (*this).max_arguments_ }

    #[inline]
    pub unsafe fn locals_count(this: *const Self) -> usize { (*this).locals_count_ }

    #[inline]
    pub unsafe fn stack_count(this: *const Self) -> usize { (*this).stack_count_ }

    #[inline]
    pub unsafe fn shared_info(this: *const Self) -> MaybeHandle<SharedFunctionInfo> { (*this).shared_info_ }

    #[inline]
    pub unsafe fn bytecode_array(this: *const Self) -> MaybeHandle<BytecodeArray> { (*this).bytecode_array_ }

    #[inline]
    pub unsafe fn outer_state(this: *const Self) -> *mut Self { (*this).outer_state_ }

    #[inline]
    pub unsafe fn HasClosure(this: *const Self) -> bool {
        (*this).type_ != frame_state_type::kLiftoffFunction && (*this).type_ != frame_state_type::kConstructInvokeStub
    }

    #[inline]
    pub unsafe fn HasContext(this: *const Self) -> bool {
        // TODO(mliedtke): Should we skip the context for the FrameState of
        // inlined wasm functions?
        // V8_ENABLE_WEBASSEMBLY
        FrameStateFunctionInfo::IsJSFunctionType((*this).type_)
            || (*this).type_ == frame_state_type::kBuiltinContinuation
            || (*this).type_ == frame_state_type::kJSToWasmBuiltinContinuation
            || (*this).type_ == frame_state_type::kWasmInlinedIntoJS
            || (*this).type_ == frame_state_type::kConstructCreateStub
            || (*this).type_ == frame_state_type::kConstructInvokeStub
    }

    /// Returns an overapproximation of the unoptimized stack frame size in bytes,
    /// as later produced by the deoptimizer. Considers both this and the chain of
    /// outer states.
    #[inline]
    pub unsafe fn total_conservative_frame_size_in_bytes(this: *const Self) -> usize {
        (*this).total_conservative_frame_size_in_bytes_
    }

    #[inline]
    pub unsafe fn GetWasmFunctionIndex(this: *const Self) -> u32 { (*this).wasm_function_index_ }

    #[inline]
    pub unsafe fn GetStateValueDescriptors(this: *mut Self) -> *mut StateValueList { &raw mut (*this).values_ }

    pub const kImpossibleValue: i32 = 0xdead;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSToWasmFrameStateDescriptor {
    pub type_: FrameStateType,
    pub bailout_id_: BytecodeOffset,
    pub frame_state_combine_: OutputFrameStateCombine,
    pub parameters_count_: u16,
    pub max_arguments_: u16,
    pub locals_count_: usize,
    pub stack_count_: usize,
    pub total_conservative_frame_size_in_bytes_: usize,
    pub values_: StateValueList,
    pub shared_info_: MaybeHandle<SharedFunctionInfo>,
    pub bytecode_array_: MaybeHandle<BytecodeArray>,
    pub outer_state_: *mut FrameStateDescriptor,
    pub wasm_function_index_: u32,
    pub return_kind_: __Cr_optional_15d95<u8>,
}

impl JSToWasmFrameStateDescriptor {
    #[inline]
    pub unsafe fn return_kind(this: *const Self) -> __Cr_optional_15d95<u8> { (*this).return_kind_ }
}

/// A deoptimization entry is a pair of the reason why we deoptimize and the
/// frame state descriptor that we have to go back to.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeoptimizationEntry {
    pub descriptor_: *mut FrameStateDescriptor,
    pub kind_: DeoptimizeKind,
    pub reason_: DeoptimizeReason,
    pub feedback_: FeedbackSource,
}

impl DeoptimizationEntry {
    #[inline]
    pub unsafe fn new(
        descriptor: *mut FrameStateDescriptor,
        kind: DeoptimizeKind,
        reason: DeoptimizeReason,
        node_id: u32,
        feedback: FeedbackSource,
    ) -> Self {
        let this = Self { descriptor_: descriptor, kind_: kind, reason_: reason, feedback_: feedback };
        this
    }

    #[inline]
    pub unsafe fn descriptor(this: *const Self) -> *mut FrameStateDescriptor { (*this).descriptor_ }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> DeoptimizeKind { (*this).kind_ }

    #[inline]
    pub unsafe fn reason(this: *const Self) -> DeoptimizeReason { (*this).reason_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PhiInstruction {
    pub virtual_register_: i32,
    pub output_: InstructionOperand,
    pub operands_: ZoneVector<i32>,
}

impl PhiInstruction {
    #[inline]
    pub unsafe fn virtual_register(this: *const Self) -> i32 { (*this).virtual_register_ }

    #[inline]
    pub unsafe fn operands(this: *const Self) -> *const ZoneVector<i32> { &raw const (*this).operands_ }

    /// TODO(dcarney): this has no real business being here, since it's internal to
    /// the register allocator, but putting it here was convenient.
    #[inline]
    pub unsafe fn output_const(this: *const Self) -> *const InstructionOperand { &raw const (*this).output_ }

    #[inline]
    pub unsafe fn output(this: *mut Self) -> *mut InstructionOperand { &raw mut (*this).output_ }
}

/// Analogue of BasicBlock for Instructions instead of Nodes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBlock {
    pub successors_: ZoneVector<RpoNumber>,
    pub predecessors_: ZoneVector<RpoNumber>,
    pub phis_: ZoneVector<*mut PhiInstruction>,
    /// Assembly order number.
    pub ao_number_: RpoNumber,
    pub rpo_number_: RpoNumber,
    pub loop_header_: RpoNumber,
    pub loop_end_: RpoNumber,
    pub pgo_execution_count_: usize,
    pub dominator_: RpoNumber,
    /// start index of arch-specific code.
    pub code_start_: i32,
    /// end index of arch-specific code.
    pub code_end_: i32,
    pub bits_132: u8,
    pub bits_133: u8,
}

impl InstructionBlock {
    /// Block contains deferred code.
    #[inline(always)]
    pub unsafe fn deferred_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_deferred_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_132, 0, 1, value as u8) }

    /// Block is a handler entry point.
    #[inline(always)]
    pub unsafe fn handler_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_handler_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_132, 1, 1, value as u8) }

    /// Block is a table switch target, implying an
    ///  indirect jump.
    #[inline(always)]
    pub unsafe fn table_switch_target_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_table_switch_target_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 2, 1, value as u8)
    }

    /// insert switch target alignment before
    /// this block
    #[inline(always)]
    pub unsafe fn align_switch_targets_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_switch_targets_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 3, 1, value as u8)
    }

    /// insert branch target alignment before
    /// this block
    #[inline(always)]
    pub unsafe fn align_branch_targets_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_branch_targets_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 4, 1, value as u8)
    }

    /// insert loop header alignment before this
    /// block
    #[inline(always)]
    pub unsafe fn align_loop_headers_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 5, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_align_loop_headers_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 5, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn needs_frame_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 6, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_needs_frame_(&mut self, value: bool) { rt::bits_set(&raw mut self.bits_132, 6, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn must_construct_frame_(&self) -> bool { rt::bits_get(&raw const self.bits_132, 7, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_must_construct_frame_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_132, 7, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn must_deconstruct_frame_(&self) -> bool { rt::bits_get(&raw const self.bits_133, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_must_deconstruct_frame_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_133, 0, 1, value as u8)
    }

    /// Just for cleaner code comments.
    #[inline(always)]
    pub unsafe fn omitted_by_jump_threading_(&self) -> bool { rt::bits_get(&raw const self.bits_133, 1, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_omitted_by_jump_threading_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits_133, 1, 1, value as u8)
    }
}

impl InstructionBlock {
    /// Instruction indexes (used by the register allocator).
    #[inline]
    pub unsafe fn first_instruction_index(this: *const Self) -> i32 { (*this).code_start_ }

    #[inline]
    pub unsafe fn last_instruction_index(this: *const Self) -> i32 { (*this).code_end_.wrapping_sub(1) }

    #[inline]
    pub unsafe fn code_start(this: *const Self) -> i32 { (*this).code_start_ }

    #[inline]
    pub unsafe fn set_code_start(this: *mut Self, start: i32) { (*this).code_start_ = start; }

    #[inline]
    pub unsafe fn code_end(this: *const Self) -> i32 { (*this).code_end_ }

    #[inline]
    pub unsafe fn set_code_end(this: *mut Self, end: i32) { (*this).code_end_ = end; }

    #[inline]
    pub unsafe fn IsDeferred(this: *const Self) -> bool { (*this).deferred_() }

    #[inline]
    pub unsafe fn IsHandler(this: *const Self) -> bool { (*this).handler_() }

    #[inline]
    pub unsafe fn MarkHandler(this: *mut Self) { (*this).set_handler_(true); }

    #[inline]
    pub unsafe fn UnmarkHandler(this: *mut Self) { (*this).set_handler_(false); }

    #[inline]
    pub unsafe fn ao_number(this: *const Self) -> RpoNumber { (*this).ao_number_ }

    #[inline]
    pub unsafe fn rpo_number(this: *const Self) -> RpoNumber { (*this).rpo_number_ }

    #[inline]
    pub unsafe fn loop_header(this: *const Self) -> RpoNumber { (*this).loop_header_ }

    #[inline]
    pub unsafe fn loop_end(this: *const Self) -> RpoNumber { (*this).loop_end_ }

    #[inline]
    pub unsafe fn IsLoopHeader(this: *const Self) -> bool { (*this).loop_end_.IsValid() }

    #[inline]
    pub unsafe fn IsTableSwitchTarget(this: *const Self) -> bool { (*this).table_switch_target_() }

    #[inline]
    pub unsafe fn ShouldAlignSwitchTarget(this: *const Self) -> bool { (*this).align_switch_targets_() }

    #[inline]
    pub unsafe fn ShouldAlignBranchTarget(this: *const Self) -> bool { (*this).align_branch_targets_() }

    #[inline]
    pub unsafe fn ShouldAlignLoopHeader(this: *const Self) -> bool { (*this).align_loop_headers_() }

    #[inline]
    pub unsafe fn IsLoopHeaderInAssemblyOrder(this: *const Self) -> bool { (*this).align_loop_headers_() }

    #[inline]
    pub unsafe fn omitted_by_jump_threading(this: *const Self) -> bool { (*this).omitted_by_jump_threading_() }

    #[inline]
    pub unsafe fn set_omitted_by_jump_threading(this: *mut Self) { (*this).set_omitted_by_jump_threading_(true); }

    #[inline]
    pub unsafe fn predecessors(this: *mut Self) -> *mut ZoneVector<RpoNumber> { &raw mut (*this).predecessors_ }

    #[inline]
    pub unsafe fn predecessors_const(this: *const Self) -> *const ZoneVector<RpoNumber> {
        &raw const (*this).predecessors_
    }

    #[inline]
    pub unsafe fn PredecessorCount(this: *const Self) -> usize {
        ZoneVector::<RpoNumber>::size(&raw const (*this).predecessors_)
    }

    #[inline]
    pub unsafe fn successors(this: *mut Self) -> *mut ZoneVector<RpoNumber> { &raw mut (*this).successors_ }

    #[inline]
    pub unsafe fn successors_const(this: *const Self) -> *const ZoneVector<RpoNumber> { &raw const (*this).successors_ }

    #[inline]
    pub unsafe fn SuccessorCount(this: *const Self) -> usize {
        ZoneVector::<RpoNumber>::size(&raw const (*this).successors_)
    }

    #[inline]
    pub unsafe fn dominator(this: *const Self) -> RpoNumber { (*this).dominator_ }

    #[inline]
    pub unsafe fn set_dominator(this: *mut Self, dominator: RpoNumber) { (*this).dominator_ = dominator; }

    #[inline]
    pub unsafe fn phis(this: *const Self) -> *const ZoneVector<*mut PhiInstruction> { &raw const (*this).phis_ }

    #[inline]
    pub unsafe fn PhiAt(this: *const Self, i: usize) -> *mut PhiInstruction {
        *ZoneVector::<*mut PhiInstruction>::op_index_const(&raw const (*this).phis_, i)
    }

    #[inline]
    pub unsafe fn AddPhi(this: *mut Self, phi: *mut PhiInstruction) {
        ZoneVector::<*mut PhiInstruction>::internal_push_back_T_8c5cf(&raw mut (*this).phis_, &raw const phi);
    }

    #[inline]
    pub unsafe fn set_ao_number(this: *mut Self, ao_number: RpoNumber) { (*this).ao_number_ = ao_number; }

    #[inline]
    pub unsafe fn set_align_switch_targets(this: *mut Self, val: bool) { (*this).set_align_switch_targets_(val); }

    #[inline]
    pub unsafe fn set_align_branch_targets(this: *mut Self, val: bool) { (*this).set_align_branch_targets_(val); }

    #[inline]
    pub unsafe fn set_align_loop_headers(this: *mut Self, val: bool) { (*this).set_align_loop_headers_(val); }

    #[inline]
    pub unsafe fn set_table_switch_target(this: *mut Self, val: bool) { (*this).set_table_switch_target_(val); }

    #[inline]
    pub unsafe fn set_pgo_execution_count(this: *mut Self, count: usize) { (*this).pgo_execution_count_ = count; }

    #[inline]
    pub unsafe fn pgo_execution_count(this: *const Self) -> usize { (*this).pgo_execution_count_ }

    #[inline]
    pub unsafe fn set_rpo_number(this: *mut Self, rpo_number: RpoNumber) { (*this).rpo_number_ = rpo_number; }

    #[inline]
    pub unsafe fn set_loop_header(this: *mut Self, head: RpoNumber) { (*this).loop_header_ = head; }

    #[inline]
    pub unsafe fn set_loop_end(this: *mut Self, end: RpoNumber) { (*this).loop_end_ = end; }

    #[inline]
    pub unsafe fn needs_frame(this: *const Self) -> bool { (*this).needs_frame_() }

    #[inline]
    pub unsafe fn mark_needs_frame(this: *mut Self) { (*this).set_needs_frame_(true); }

    #[inline]
    pub unsafe fn must_construct_frame(this: *const Self) -> bool { (*this).must_construct_frame_() }

    #[inline]
    pub unsafe fn mark_must_construct_frame(this: *mut Self) { (*this).set_must_construct_frame_(true); }

    #[inline]
    pub unsafe fn must_deconstruct_frame(this: *const Self) -> bool { (*this).must_deconstruct_frame_() }

    #[inline]
    pub unsafe fn mark_must_deconstruct_frame(this: *mut Self) { (*this).set_must_deconstruct_frame_(true); }

    #[inline]
    pub unsafe fn clear_must_deconstruct_frame(this: *mut Self) { (*this).set_must_deconstruct_frame_(false); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintableInstructionBlock {
    pub block_: *const InstructionBlock,
    pub code_: *const InstructionSequence,
}

/// Represents architecture-specific generated code before, during, and after
/// register allocation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequence {
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub instruction_blocks_: *mut ZoneVector<*mut InstructionBlock>,
    pub ao_blocks_: *mut ZoneVector<*mut InstructionBlock>,
    pub source_positions_: ZoneAbslFlatHashMap_ae9c,
    pub constants_: ConstantMap,
    pub immediates_: ZoneVector<Constant>,
    pub rpo_immediates_: ZoneVector<RpoNumber>,
    pub instructions_: ZoneVector<*mut Instruction>,
    pub instruction_permutation_: ZoneVector<*mut Instruction>,
    pub next_virtual_register_: i32,
    pub reference_maps_: ZoneVector<*mut ReferenceMap>,
    pub representations_: ZoneVector<u8>,
    pub representation_mask_: i32,
    pub deoptimization_entries_: ZoneVector<DeoptimizationEntry>,
    /// Used at construction time
    pub current_block_: *mut InstructionBlock,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for InstructionSequence {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSequence) { InstructionSequence::dtor(this) }
}

impl InstructionSequence {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ConstantMap::internal_dtor_01029(&raw mut (*this).constants_);
        ZoneAbslFlatHashMap_ae9c::internal_dtor_511c9(&raw mut (*this).source_positions_);
    }

    #[inline]
    pub unsafe fn VirtualRegisterCount(this: *const Self) -> i32 { (*this).next_virtual_register_ }

    #[inline]
    pub unsafe fn instruction_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> {
        (*this).instruction_blocks_
    }

    #[inline]
    pub unsafe fn ao_blocks(this: *const Self) -> *const ZoneVector<*mut InstructionBlock> { (*this).ao_blocks_ }

    #[inline]
    pub unsafe fn InstructionBlockCount(this: *const Self) -> i32 {
        ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks_) as i32
    }

    #[inline]
    pub unsafe fn InstructionBlockAt(this: *mut Self, rpo_number: RpoNumber) -> *mut InstructionBlock {
        *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks_, rpo_number.ToSize())
    }

    #[inline]
    pub unsafe fn LastLoopInstructionIndex(this: *mut Self, block: *const InstructionBlock) -> i32 {
        InstructionBlock::last_instruction_index(*ZoneVector::<*mut InstructionBlock>::at(
            (*this).instruction_blocks_,
            InstructionBlock::loop_end(block).ToSize().wrapping_sub(1),
        ))
    }

    #[inline]
    pub unsafe fn InstructionBlockAt_const(this: *const Self, rpo_number: RpoNumber) -> *const InstructionBlock {
        *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks_, rpo_number.ToSize())
    }

    #[inline]
    pub unsafe fn GetInstructionBlock(this: *const Self, instruction_index: i32) -> *mut InstructionBlock {
        Instruction::block(*ZoneVector::<*mut Instruction>::op_index_const(
            Self::instructions(this),
            instruction_index as usize,
        ))
    }

    #[inline]
    pub unsafe fn DefaultRepresentation() -> MachineRepresentation { MachineType::PointerRepresentation() }

    #[inline]
    pub unsafe fn IsReference(this: *const Self, virtual_register: i32) -> bool {
        CanBeTaggedOrCompressedPointer(Self::GetRepresentation(this, virtual_register))
    }

    #[inline]
    pub unsafe fn IsFP(this: *const Self, virtual_register: i32) -> bool {
        IsFloatingPoint(Self::GetRepresentation(this, virtual_register))
    }

    #[inline]
    pub unsafe fn representation_mask(this: *const Self) -> i32 { (*this).representation_mask_ }

    #[inline]
    pub unsafe fn HasFPVirtualRegisters(this: *const Self) -> bool {
        let kFPRepMask: i32 = 2031616;
        (Self::representation_mask(this) & kFPRepMask) != 0
    }

    #[inline]
    pub unsafe fn HasSimd128VirtualRegisters(this: *const Self) -> bool {
        let kSimd128RepMask: i32 = 524288;
        (Self::representation_mask(this) & kSimd128RepMask) != 0
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *const *mut Instruction {
        ZoneVector::<*mut Instruction>::begin_const(&raw const (*this).instructions_)
    }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *const *mut Instruction {
        ZoneVector::<*mut Instruction>::end_const(&raw const (*this).instructions_)
    }

    #[inline]
    pub unsafe fn instructions(this: *const Self) -> *const ZoneVector<*mut Instruction> {
        &raw const (*this).instructions_
    }

    #[inline]
    pub unsafe fn LastInstructionIndex(this: *const Self) -> i32 {
        (ZoneVector::<*mut Instruction>::size(Self::instructions(this)) as i32).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn InstructionAt(this: *const Self, index: i32) -> *mut Instruction {
        *ZoneVector::<*mut Instruction>::op_index_const(&raw const (*this).instructions_, index as usize)
    }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn reference_maps(this: *const Self) -> *const ZoneVector<*mut ReferenceMap> {
        &raw const (*this).reference_maps_
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn AddConstant(this: *mut Self, mut virtual_register: i32, mut constant: Constant) {
        // TODO(titzer): allow RPO numbers as constants?
        unordered_map_i32_Constant_58c4::emplace_i32_ref_Constant_ref(
            &raw mut (*this).constants_.base,
            &raw mut virtual_register,
            &raw mut constant,
        );
    }

    #[inline]
    pub unsafe fn GetConstant(this: *const Self, virtual_register: i32) -> Constant {
        let it = unordered_map_i32_Constant_58c4::find_i32_ref_const(
            &raw const (*this).constants_.base,
            &raw const virtual_register,
        );
        (*it.op_arrow()).second
    }

    #[inline]
    pub unsafe fn rpo_immediates(this: *mut Self) -> *mut ZoneVector<RpoNumber> { &raw mut (*this).rpo_immediates_ }

    #[inline]
    pub unsafe fn AddImmediate(this: *mut Self, constant: *const Constant) -> ImmediateOperand {
        if RelocInfo::IsNoInfo((*constant).rmode()) {
            if (*constant).type_() == Constant::kRpoNumber {
                // Ideally we would inline RPO numbers into the operand, however jump-
                // threading modifies RPO values and so we indirect through a vector
                // of rpo_immediates to enable rewriting. We keep this separate from the
                // immediates vector so that we don't repeatedly push the same rpo
                // number.
                let rpo_number = (*constant).ToRpoNumber();
                *ZoneVector::<RpoNumber>::op_index(Self::rpo_immediates(this), rpo_number.ToSize()) = rpo_number;
                return ImmediateOperand::new(ImmediateOperand::INDEXED_RPO, rpo_number.ToInt());
            } else if (*constant).type_() == Constant::kInt32 {
                return ImmediateOperand::new(ImmediateOperand::INLINE_INT32, (*constant).ToInt32());
            } else if (*constant).type_() == Constant::kInt64 && (*constant).FitsInInt32() {
                return ImmediateOperand::new(ImmediateOperand::INLINE_INT64, (*constant).ToInt32());
            }
        }
        let index = ZoneVector::<Constant>::size(&raw const (*this).immediates_) as i32;
        ZoneVector::<Constant>::internal_push_back_T_8c5cf(&raw mut (*this).immediates_, constant);
        ImmediateOperand::new(ImmediateOperand::INDEXED_IMM, index)
    }

    #[inline]
    pub unsafe fn GetImmediate(this: *const Self, op: *const ImmediateOperand) -> Constant {
        match (*op).type_() {
            ImmediateOperand::INLINE_INT32 => {
                return {
                    rt::local!(v_1, Constant);
                    Constant::ctor(v_1, (*op).inline_int32_value());
                    *v_1
                };
            }
            ImmediateOperand::INLINE_INT64 => return Constant::new_isize((*op).inline_int64_value()),
            ImmediateOperand::INDEXED_RPO => {
                let index = (*op).indexed_value();
                return Constant::new_RpoNumber(*ZoneVector::<RpoNumber>::op_index_const(
                    &raw const (*this).rpo_immediates_,
                    index as usize,
                ));
            }
            ImmediateOperand::INDEXED_IMM => {
                let index = (*op).indexed_value();
                return *ZoneVector::<Constant>::op_index_const(&raw const (*this).immediates_, index as usize);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn GetDeoptimizationEntryCount(this: *const Self) -> i32 {
        ZoneVector::<DeoptimizationEntry>::size(&raw const (*this).deoptimization_entries_) as i32
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn IncreaseRpoForTesting(this: *mut Self, rpo_count: usize) {
        ZoneVector::<RpoNumber>::internal_resize_usize_eb4f7(Self::rpo_immediates(this), rpo_count);
    }

    /// TODO(yolanda): Some of the CHECKs below may be switched to DCHECK. We will
    /// update it after we get some coverage.
    #[inline]
    pub unsafe fn ReorderBlocks(this: *mut Self, permutation: base_Vector_02473<i32>) {
        let _cmp = CmpEQImpl_usize_usize(
            permutation.size(),
            ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks_),
        );
        rt::check!(_cmp, V8_Fatal, c"permutation.size() == instruction_blocks_->size()");
        let mut block_permutation = Zone::internal_New_T_102_41a51::<ZoneVector<*mut InstructionBlock>>(
            Self::zone(this),
            ZoneVector::<*mut InstructionBlock>::new_usize_T_Zone_ptr(
                permutation.size(),
                std::ptr::null_mut::<InstructionBlock>(),
                Self::zone(this),
            ),
        );
        __Cr_swap_T_T_41_4e003::<*mut ZoneVector<*mut InstructionBlock>>(
            &raw mut (*this).instruction_blocks_,
            &raw mut block_permutation,
        );
        ZoneVector::<*mut Instruction>::internal_resize_usize_c82b9(
            &raw mut (*this).instruction_permutation_,
            ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_),
        );
        __Cr_swap_T_T_41_242e7::<*mut Instruction>(
            &raw mut (*this).instruction_permutation_,
            &raw mut (*this).instructions_,
        );
        let mut cur_start: i32 = 0;
        for i in 0..permutation.size() {
            let _cmp = CmpGEImpl_i32_i32(*permutation.op_index(i), 0);
            rt::check!(_cmp, V8_Fatal, c"permutation[i] >= 0");
            let _cmp = CmpLTImpl_i32_i32(
                *permutation.op_index(i),
                ZoneVector::<*mut InstructionBlock>::size((*this).instruction_blocks_) as i32,
            );
            rt::check!(_cmp, V8_Fatal, c"permutation[i] < static_cast<int32_t>(instruction_blocks_->size())");
            *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks_, i) =
                *ZoneVector::<*mut InstructionBlock>::at(block_permutation, *permutation.op_index(i) as usize);
            let cur_block = *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks_, i);
            InstructionBlock::set_rpo_number(cur_block, RpoNumber::FromInt(i as i32));
            let rpo = *ZoneVector::<RpoNumber>::at(Self::rpo_immediates(this), *permutation.op_index(i) as usize);
            if rpo.IsValid() {
                rt::check!(rpo.ToInt() == *permutation.op_index(i), V8_Fatal, c"rpo.ToInt() == permutation[i]");
                let fw = InstructionBlock::rpo_number(cur_block);
                if fw.op_ne(rpo) {
                    *ZoneVector::<RpoNumber>::at(Self::rpo_immediates(this), rpo.ToSize()) = fw;
                }
            }
            let mut cur_end = cur_start;
            let mut j = InstructionBlock::code_start(cur_block);
            while j < InstructionBlock::code_end(cur_block) {
                rt::check!(
                    j < ZoneVector::<*mut Instruction>::size(&raw const (*this).instruction_permutation_) as i32,
                    V8_Fatal,
                    c"j < static_cast<int>(instruction_permutation_.size())"
                );
                let instr = *ZoneVector::<*mut Instruction>::at(&raw mut (*this).instruction_permutation_, j as usize);
                rt::check!(!instr.is_null(), V8_Fatal, c"instr");
                rt::check!(
                    cur_end < ZoneVector::<*mut Instruction>::size(&raw const (*this).instructions_) as i32,
                    V8_Fatal,
                    c"cur_end < static_cast<int>(instructions_.size())"
                );
                *ZoneVector::<*mut Instruction>::at(&raw mut (*this).instructions_, cur_end as usize) = instr;
                let ref_map = Instruction::reference_map(instr);
                if !ref_map.is_null() {
                    ReferenceMap::set_instruction_position(ref_map, cur_end);
                }
                j = j.wrapping_add(1);
                cur_end = cur_end.wrapping_add(1);
            }
            InstructionBlock::set_code_start(cur_block, cur_start);
            InstructionBlock::set_code_end(cur_block, cur_end);
            cur_start = cur_end;
        }
        for i in 0..permutation.size() {
            // Map loop_head, loop_end, dominator, predecessors, successors.
            let cur_block = *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks_, i);
            if InstructionBlock::loop_header(cur_block).IsValid() {
                let old_number = InstructionBlock::loop_header(cur_block).ToInt();
                InstructionBlock::set_loop_header(
                    cur_block,
                    InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                        block_permutation,
                        old_number as usize,
                    )),
                );
            }
            if InstructionBlock::IsLoopHeader(cur_block) {
                let old_number = InstructionBlock::loop_end(cur_block).ToInt();
                // Ensure the backedge block is always behind the LoopHeader and update
                // the loop end for later Loop Rotation.
                let _cmp = CmpGEImpl_i32_i32(old_number, 1);
                rt::check!(_cmp, V8_Fatal, c"old_number >= 1");
                let backedge_block_new_number = InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                    block_permutation,
                    old_number.wrapping_sub(1) as usize,
                ))
                .ToInt();
                let _cmp = CmpLTImpl_usize_i32(i, backedge_block_new_number);
                rt::check!(_cmp, V8_Fatal, c"i < backedge_block_new_number");
                InstructionBlock::set_loop_end(
                    cur_block,
                    RpoNumber::FromInt(backedge_block_new_number.wrapping_add(1)),
                );
            }
            if InstructionBlock::dominator(cur_block).IsValid() {
                let old_number = InstructionBlock::dominator(cur_block).ToInt();
                InstructionBlock::set_dominator(
                    cur_block,
                    InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                        block_permutation,
                        old_number as usize,
                    )),
                );
            }
            let range_1 = InstructionBlock::successors(cur_block);
            for succ in rt::each(ZoneVector::<RpoNumber>::begin(range_1), ZoneVector::<RpoNumber>::end(range_1)) {
                let old_number = (*succ).ToInt();
                *succ = InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                    block_permutation,
                    old_number as usize,
                ));
            }
            let range_2 = InstructionBlock::predecessors(cur_block);
            for pred in rt::each(ZoneVector::<RpoNumber>::begin(range_2), ZoneVector::<RpoNumber>::end(range_2)) {
                let old_number = (*pred).ToInt();
                *pred = InstructionBlock::rpo_number(*ZoneVector::<*mut InstructionBlock>::at(
                    block_permutation,
                    old_number as usize,
                ));
            }
        }
        // jump-threading will update assembly order using ao_blocks. Need to
        // reorder the ao_blocks too.
        Self::RecomputeAssemblyOrderForTesting(this);
    }
}

pub const kConditionalTrapEndOffsetOfCondition: usize = 3;

pub const kBranchEndOffsetOfFalseBlock: usize = 1;

pub const kBranchEndOffsetOfTrueBlock: usize = 2;

pub const kConditionalBranchEndOffsetOfCondition: usize = 4;
